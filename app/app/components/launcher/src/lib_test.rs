//! What the unit tests share: a computer that is not there, its settings and its texts.

use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use jiff::Timestamp;
use jiff::tz::TimeZone;

use crate::adapters::primary::permanentrun::cli::permanent_run_terminal_config::PermanentRunTerminalConfig;
use crate::adapters::primary::permanentrun::cli::permanent_run_to_text_mapper::PermanentRunToTextMapper;
use crate::adapters::primary::serving::cli::load_settings_command::LoadSettingsCommand;
use crate::adapters::primary::serving::cli::settings_error_to_text_mapper::SettingsErrorToTextMapper;
use crate::adapters::primary::serving::cli::start_to_text_mapper::StartToTextMapper;
use crate::adapters::primary::serving::cli::terminal_style_config::TerminalStyleConfig;
use crate::core::application::clock_service::MockClockService;
use crate::core::application::failed_update_repository::MockFailedUpdateRepository;
use crate::core::application::load_settings_use_case::LoadSettingsUseCase;
use crate::core::application::permanent_job_service::MockPermanentJobService;
use crate::core::application::permanent_run_ports::PermanentRunPorts;
use crate::core::application::port_probe_service::MockPortProbeService;
use crate::core::application::run_log_repository::MockRunLogRepository;
use crate::core::application::running_trainer_service::MockRunningTrainerService;
use crate::core::application::service_program_repository::MockServiceProgramRepository;
use crate::core::application::settings_error::SettingsError;
use crate::core::application::settings_repository::MockSettingsRepository;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::core::domain::port_value_object::PortValueObject;
use crate::core::domain::running_trainer_value_object::RunningTrainerValueObject;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

/// The port of the trainer that runs.
pub(crate) const PORT: u16 = 4747;
/// The version of the program that runs the command.
pub(crate) const NEW: &str = "2.0.0";

/// Ports that refuse every call a test did not expect.
#[derive(Default)]
pub(crate) struct PortMocks {
    pub(crate) job: MockPermanentJobService,
    pub(crate) programs: MockServiceProgramRepository,
    pub(crate) failed_updates: MockFailedUpdateRepository,
    pub(crate) log: MockRunLogRepository,
    pub(crate) trainers: MockRunningTrainerService,
    pub(crate) port_uses: MockPortProbeService,
    pub(crate) clock: MockClockService,
}

impl PortMocks {
    /// A Mac with the permanent run on or off.
    pub(crate) fn mac(on: bool) -> Self {
        let mut mocks = Self::default();
        mocks.job.expect_is_supported().return_const(true);
        mocks.job.expect_is_on().returning(move || Ok(on));
        mocks.log.expect_port().return_const(on.then_some(PORT));
        mocks.let_time_pass();
        mocks
    }

    /// Every pause moves the clock on.
    fn let_time_pass(&mut self) {
        let now = Arc::new(Mutex::new(Timestamp::UNIX_EPOCH));
        let told = Arc::clone(&now);
        self.clock
            .expect_now()
            .returning(move || *told.lock().unwrap());
        self.clock.expect_pause().returning(move |length| {
            *now.lock().unwrap() += length;
        });
    }

    /// The port is free, or who uses it.
    pub(crate) fn port_is(mut self, used: PortUseEnum) -> Self {
        self.port_uses.expect_probe().return_const(used);
        self
    }

    /// The installed program is replaced and started.
    pub(crate) fn takes_a_program(mut self) -> Self {
        self.programs.expect_install().times(1).returning(|| Ok(()));
        self.job.expect_stop().returning(|| Ok(()));
        self.job.expect_start().returning(|| Ok(()));
        self.log.expect_empty().returning(|| Ok(()));
        self.log
            .expect_last_lines()
            .returning(|| vec!["no words".to_owned()]);
        self
    }

    /// A trainer of this version answers at every port.
    pub(crate) fn answers(mut self, version: &str) -> Self {
        self.trainers
            .expect_find()
            .return_const(Some(trainer(version, false)));
        self
    }

    pub(crate) fn ports(self) -> PermanentRunPorts {
        PermanentRunPorts {
            job: Arc::new(self.job),
            programs: Arc::new(self.programs),
            failed_updates: Arc::new(self.failed_updates),
            log: Arc::new(self.log),
            trainers: Arc::new(self.trainers),
            port_uses: Arc::new(self.port_uses),
            clock: Arc::new(self.clock),
        }
    }
}

pub(crate) fn trainer(version: &str, typing: bool) -> RunningTrainerValueObject {
    RunningTrainerValueObject {
        version: version.to_owned(),
        typing,
    }
}

/// The answer of a future whose computer answers at once.
pub(crate) fn now<T>(future: impl Future<Output = T>) -> T {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(answer) => answer,
        Poll::Pending => panic!("the computer answers at once"),
    }
}

/// Settings that name this port, or a file that cannot be read.
fn settings_at(port: Option<u16>) -> LoadSettingsCommand {
    let mut repository = MockSettingsRepository::new();
    repository.expect_find().returning(move |file| {
        let unreadable = || SettingsError::Unreadable {
            file: file.to_path_buf(),
            reason: "no rights".to_owned(),
        };
        let port = port.and_then(|port| PortValueObject::from_number(port.into()));
        Ok(Some(TrainerSettingsValueObject {
            port: port.ok_or_else(unreadable)?,
            ..TrainerSettingsValueObject::defaults(Path::new("/h"))
        }))
    });
    settings_from(repository)
}

/// Settings of the home folder `/h`, read from this repository.
pub(crate) fn settings_from(repository: MockSettingsRepository) -> LoadSettingsCommand {
    let home = PathBuf::from("/h");
    LoadSettingsCommand::new(
        LoadSettingsUseCase::new(
            Arc::new(repository),
            home.join("s.yaml"),
            TrainerSettingsValueObject::defaults(&home),
        ),
        SettingsErrorToTextMapper::new(home, TerminalStyleConfig::new(false)),
    )
}

/// The texts without color, for a home folder `/h`.
pub(crate) fn texts() -> PermanentRunToTextMapper {
    let style = TerminalStyleConfig::new(false);
    PermanentRunToTextMapper {
        starts: StartToTextMapper::new(PathBuf::from("/h"), style),
        style,
        address: "own".to_owned(),
        settings_file: PathBuf::from("/h/s.yaml"),
        zone: TimeZone::UTC,
    }
}

/// This version with settings that name the port, or with broken ones.
pub(crate) fn terminal(port: Option<u16>) -> PermanentRunTerminalConfig {
    PermanentRunTerminalConfig {
        version: NEW.to_owned(),
        settings: settings_at(port),
        texts: texts(),
    }
}

/// What a command printed and its exit code.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Ended {
    pub(crate) code: u8,
    pub(crate) out: String,
    pub(crate) err: String,
}

/// Runs a command on two streams of its own.
pub(crate) async fn ended(command: impl AsyncFnOnce(&mut Vec<u8>, &mut Vec<u8>) -> u8) -> Ended {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = command(&mut out, &mut err).await;
    let text = |bytes| String::from_utf8(bytes).unwrap();
    Ended {
        code,
        out: text(out),
        err: text(err),
    }
}
