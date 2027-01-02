//! Everything the permanent run needs from outside.

use std::sync::Arc;

use super::clock_service::ClockService;
use super::failed_update_repository::FailedUpdateRepository;
use super::permanent_job_service::PermanentJobService;
use super::port_probe_service::PortProbeService;
use super::run_log_repository::RunLogRepository;
use super::running_trainer_service::RunningTrainerService;
use super::service_program_repository::ServiceProgramRepository;

/// The ports of the permanent run, one of each.
#[derive(Debug, Clone)]
pub struct PermanentRunPorts {
    pub job: Arc<dyn PermanentJobService>,
    pub programs: Arc<dyn ServiceProgramRepository>,
    pub failed_updates: Arc<dyn FailedUpdateRepository>,
    pub log: Arc<dyn RunLogRepository>,
    pub trainers: Arc<dyn RunningTrainerService>,
    pub port_uses: Arc<dyn PortProbeService>,
    pub clock: Arc<dyn ClockService>,
}

impl PermanentRunPorts {
    /// The port the trainer was started at; the settings may name another one since then.
    pub(crate) fn running_port(&self, settings_port: u16) -> u16 {
        self.log.port().unwrap_or(settings_port)
    }
}

#[cfg(test)]
#[path = "permanent_run_ports_test.rs"]
mod permanent_run_ports_test;
