//! Wiring of the component: its adapters behind its ports.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use jiff::tz::TimeZone;
use utoipa::OpenApi as _;
use utoipa::openapi::OpenApi;

use crate::adapters::primary::permanentrun::cli::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::adapters::primary::permanentrun::cli::permanent_run_to_text_mapper::PermanentRunToTextMapper;
use crate::adapters::primary::permanentrun::cli::show_permanent_run_command::ShowPermanentRunCommand;
use crate::adapters::primary::permanentrun::cli::turn_off_command::TurnOffCommand;
use crate::adapters::primary::permanentrun::cli::turn_on_command::TurnOnCommand;
use crate::adapters::primary::permanentrun::cli::update_permanent_run_command::UpdatePermanentRunCommand;
use crate::adapters::primary::serving::cli::load_settings_command::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::serve_command::{FAILED, ServeCommand, print};
use crate::adapters::primary::serving::cli::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::start_to_text_mapper::StartToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::adapters::primary::serving::http::axum_config;
use crate::adapters::primary::serving::http::caller_guard_config::CallerGuardConfig;
use crate::adapters::primary::serving::http::openapi_config::OpenapiConfig;
use crate::adapters::secondary::clock::os::os_clock_service::OsClockService;
use crate::adapters::secondary::computeraddress::udp::udp_computer_address_service::UdpComputerAddressService;
use crate::adapters::secondary::failedupdate::filesystem::filesystem_failed_update_repository::FilesystemFailedUpdateRepository;
use crate::adapters::secondary::permanentjob::launchctl::launchctl_permanent_job_service::LaunchctlPermanentJobService;
use crate::adapters::secondary::portprobe::http::http_port_probe_service::HttpPortProbeService;
use crate::adapters::secondary::runlog::filesystem::filesystem_run_log_repository::FilesystemRunLogRepository;
use crate::adapters::secondary::runningtrainer::http::http_running_trainer_service::HttpRunningTrainerService;
use crate::adapters::secondary::serviceprogram::filesystem::filesystem_service_program_repository::FilesystemServiceProgramRepository;
use crate::adapters::secondary::settings::filesystem::filesystem_settings_repository::FilesystemSettingsRepository;
use crate::core::application::computer_address_service::ComputerAddressService as _;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::application::page_source::PageSource;
use crate::core::application::permanent_run_ports::PermanentRunPorts;
use crate::core::application::plan_start_use_case::PlanStartUseCase;
use crate::core::application::show_permanent_run_use_case::ShowPermanentRunUseCase;
use crate::core::application::turn_off_use_case::TurnOffUseCase;
use crate::core::application::turn_on_use_case::TurnOnUseCase;
use crate::core::application::update_permanent_run_use_case::UpdatePermanentRunUseCase;
use crate::core::application::watch_typing_use_case::WatchTypingUseCase;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

const SETTINGS_FILE: &str = ".config/typetrainer/config.yaml";
/// Everything the permanent run installs.
const SERVICE_FOLDER: &str = ".local/share/typetrainer/service";
const LOG_FILE: &str = "log.txt";
const FAILED_UPDATE_FILE: &str = "failed-update.json";
/// The names of this computer, one a line.
const HOST_NAMES: &str = include_str!("../config/host-names.txt");

/// Builds the component for the program.
#[derive(Debug)]
pub struct LauncherConfig {
    home: PathBuf,
    style: TerminalStyleConfig,
}

impl LauncherConfig {
    /// The component for the user with this home folder, its messages plain.
    #[must_use]
    pub const fn new(home: PathBuf) -> Self {
        Self {
            home,
            style: TerminalStyleConfig::new(false),
        }
    }

    /// Colored messages on a terminal, unless `no_color`, `NO_COLOR` or `TERM=dumb` forbids
    /// them; `env` reads an environment variable.
    #[must_use]
    pub fn styled(
        self,
        no_color: bool,
        is_terminal: bool,
        env: impl Fn(&str) -> Option<String>,
    ) -> Self {
        Self {
            style: TerminalStyleConfig::detect(no_color, is_terminal, env),
            ..self
        }
    }

    /// The command that reads the settings of a start.
    #[must_use]
    pub fn load_settings_command(&self) -> LoadSettingsCommand {
        LoadSettingsCommand::new(
            LoadSettingsUseCase::new(
                Arc::new(FilesystemSettingsRepository::new(self.home.clone())),
                self.home.join(SETTINGS_FILE),
                TrainerSettingsValueObject::defaults(&self.home),
            ),
            SettingsErrorToTextMapper::new(self.home.clone(), self.style),
        )
    }

    /// The command that starts a trainer of this version with the settings of `config_file`,
    /// or of the usual file.
    #[must_use]
    pub fn serve_command(&self, version: &str, config_file: Option<PathBuf>) -> ServeCommand {
        ServeCommand {
            config_file,
            version: version.to_owned(),
            settings: self.load_settings_command(),
            plan: PlanStartUseCase::new(
                Arc::new(HttpPortProbeService),
                Arc::new(UdpComputerAddressService),
            ),
            texts: StartToTextMapper::new(self.home.clone(), self.style),
        }
    }

    /// The command that lets this version run all the time.
    #[must_use]
    pub fn turn_on_command(&self, version: &str, ports: &PermanentRunPorts) -> TurnOnCommand {
        TurnOnCommand {
            terminal: self.terminal(version),
            use_case: TurnOnUseCase::new(ports.clone(), version.to_owned()),
        }
    }

    /// The command that ends the permanent run.
    #[must_use]
    pub fn turn_off_command(&self, version: &str, ports: &PermanentRunPorts) -> TurnOffCommand {
        TurnOffCommand {
            terminal: self.terminal(version),
            use_case: TurnOffUseCase::new(ports.clone()),
        }
    }

    /// The command that moves the permanent run to this version.
    #[must_use]
    pub fn update_permanent_run_command(
        &self,
        version: &str,
        ports: &PermanentRunPorts,
    ) -> UpdatePermanentRunCommand {
        UpdatePermanentRunCommand {
            terminal: self.terminal(version),
            use_case: UpdatePermanentRunUseCase::new(ports.clone(), version.to_owned()),
        }
    }

    /// The command that shows how the permanent run is.
    #[must_use]
    pub fn show_permanent_run_command(
        &self,
        version: &str,
        ports: &PermanentRunPorts,
    ) -> ShowPermanentRunCommand {
        ShowPermanentRunCommand {
            terminal: self.terminal(version),
            use_case: ShowPermanentRunUseCase::new(ports.clone()),
        }
    }

    /// What the permanent run of `program` needs of this computer; the system knows its job by
    /// `job_name`.
    #[must_use]
    pub fn permanent_run_ports(&self, job_name: &str, program: PathBuf) -> PermanentRunPorts {
        let folder = self.home.join(SERVICE_FOLDER);
        let programs = FilesystemServiceProgramRepository::new(program, folder.clone());
        let log = FilesystemRunLogRepository::new(folder.join(LOG_FILE));
        PermanentRunPorts {
            job: Arc::new(LaunchctlPermanentJobService::new(
                &self.home,
                job_name,
                programs.program(),
                log.file(),
            )),
            failed_updates: Arc::new(FilesystemFailedUpdateRepository::new(
                folder.join(FAILED_UPDATE_FILE),
            )),
            programs: Arc::new(programs),
            log: Arc::new(log),
            trainers: Arc::new(HttpRunningTrainerService),
            port_uses: Arc::new(HttpPortProbeService),
            clock: Arc::new(OsClockService),
        }
    }

    fn terminal(&self, version: &str) -> PermanentRunTerminalConfig {
        PermanentRunTerminalConfig {
            version: version.to_owned(),
            settings: self.load_settings_command(),
            texts: PermanentRunToTextMapper {
                starts: StartToTextMapper::new(self.home.clone(), self.style),
                style: self.style,
                address: UdpComputerAddressService.own(),
                settings_file: self.home.join(SETTINGS_FILE),
                zone: TimeZone::system(),
            },
        }
    }

    /// Tells why another command could not do its work, and gives its exit code.
    pub fn failed(&self, reason: &str, err: &mut dyn Write) -> u8 {
        let texts = StartToTextMapper::new(self.home.clone(), self.style);
        print(err, &texts.failed(reason));
        FAILED
    }

    /// The page, the status and the given calls, for the browser of this trainer only.
    pub fn trainer(version: &str, page: PageSource, calls: Router) -> Router {
        let typing = WatchTypingUseCase::new(Arc::new(OsClockService));
        let routes = axum_config::routes(version, typing, page, calls);
        CallerGuardConfig::of_names(HOST_NAMES).protect(routes)
    }

    /// The description of the program and its status call.
    #[must_use]
    pub fn api() -> OpenApi {
        OpenapiConfig::openapi()
    }
}

#[cfg(test)]
#[path = "launcher_config_test.rs"]
mod launcher_config_test;
