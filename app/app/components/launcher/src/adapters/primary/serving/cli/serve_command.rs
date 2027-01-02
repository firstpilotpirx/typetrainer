//! `typetrainer serve`: runs the trainer until it is stopped.

use std::fmt;
use std::io::{self, ErrorKind, Write};
use std::net::Ipv4Addr;
use std::path::PathBuf;

use axum::Router;
use tokio::net::TcpListener;

use super::load_settings_command::LoadSettingsCommand;
use super::start_to_text_mapper::StartToTextMapper;
use crate::adapters::primary::serving::http::http_server_runner;
use crate::core::application::plan_start_use_case::PlanStartUseCase;
use crate::core::domain::start_plan_enum::StartPlanEnum;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

pub(crate) const DONE: u8 = 0;
pub(crate) const FAILED: u8 = 1;

/// Starts the trainer, or shows the one that runs already.
pub struct ServeCommand {
    pub(crate) config_file: Option<PathBuf>,
    pub(crate) version: String,
    pub(crate) settings: LoadSettingsCommand,
    pub(crate) plan: PlanStartUseCase,
    pub(crate) texts: StartToTextMapper,
}

impl fmt::Debug for ServeCommand {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ServeCommand")
            .finish_non_exhaustive()
    }
}

impl ServeCommand {
    /// Serves what `build` makes of the settings until `stop` is over, and gives the exit code.
    /// The links go to `out`, the reason of a failed start to `err`.
    pub async fn run<B>(
        &self,
        build: B,
        stop: impl Future<Output = ()> + Send + 'static,
        out: &mut dyn Write,
        err: &mut dyn Write,
    ) -> u8
    where
        B: AsyncFnOnce(&TrainerSettingsValueObject) -> Result<Router, String>,
    {
        let settings = match self.settings.run(self.config_file.as_deref(), err) {
            Ok(settings) => settings,
            Err(code) => return code,
        };
        let running = match self.plan.execute(&settings).await {
            StartPlanEnum::Reuse(link) => {
                print(out, &self.texts.reused(&link));
                return DONE;
            }
            StartPlanEnum::PortTaken => {
                print(err, &self.port_taken(&settings));
                return FAILED;
            }
            StartPlanEnum::Serve { link, devices } => {
                self.texts.running(&self.version, &link, &devices)
            }
        };
        let (listener, router) = match self.prepare(&settings, build).await {
            Ok(prepared) => prepared,
            Err(text) => {
                print(err, &text);
                return FAILED;
            }
        };
        print(out, &running);
        match http_server_runner::serve(listener, router, stop).await {
            Ok(()) => DONE,
            Err(error) => {
                print(err, &self.texts.failed(&error.to_string()));
                FAILED
            }
        }
    }

    /// Takes the port, then builds the calls; a failed build gives the port back.
    async fn prepare<B>(
        &self,
        settings: &TrainerSettingsValueObject,
        build: B,
    ) -> Result<(TcpListener, Router), String>
    where
        B: AsyncFnOnce(&TrainerSettingsValueObject) -> Result<Router, String>,
    {
        let listener = TcpListener::bind((reach(settings), settings.port()))
            .await
            .map_err(|error| self.not_bound(settings, &error))?;
        let router = build(settings)
            .await
            .map_err(|reason| self.texts.failed(&reason))?;
        Ok((listener, router))
    }

    fn not_bound(&self, settings: &TrainerSettingsValueObject, error: &io::Error) -> String {
        if error.kind() == ErrorKind::AddrInUse {
            return self.port_taken(settings);
        }
        let reason = format!("port {} cannot be opened: {error}", settings.port());
        self.texts.failed(&reason)
    }

    fn port_taken(&self, settings: &TrainerSettingsValueObject) -> String {
        let file = self.settings.source(self.config_file.as_deref());
        self.texts.port_taken(settings.port(), file)
    }
}

/// Who can connect: only this computer, or its whole network.
const fn reach(settings: &TrainerSettingsValueObject) -> Ipv4Addr {
    if settings.network() {
        Ipv4Addr::UNSPECIFIED
    } else {
        Ipv4Addr::LOCALHOST
    }
}

/// Nobody reads the text when the stream is closed; the trainer works without it.
pub(crate) fn print(stream: &mut dyn Write, text: &str) {
    let _ = stream
        .write_all(text.as_bytes())
        .and_then(|()| stream.flush());
}

#[cfg(test)]
#[path = "serve_command_test.rs"]
mod serve_command_test;
