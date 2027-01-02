//! Start of the trainer: settings, reuse of a running trainer, page and host check.

#![forbid(unsafe_code)]

mod adapters;
mod core;
mod launcher_config;

pub use core::application::clock_service::ClockService;
pub use core::application::failed_update_repository::FailedUpdateRepository;
pub use core::application::page_source::PageSource;
pub use core::application::permanent_job_service::PermanentJobService;
pub use core::application::permanent_run_error::PermanentRunError;
pub use core::application::permanent_run_ports::PermanentRunPorts;
pub use core::application::port_probe_service::PortProbeService;
pub use core::application::run_log_repository::RunLogRepository;
pub use core::application::running_trainer_service::RunningTrainerService;
pub use core::application::service_program_repository::ServiceProgramRepository;
pub use core::domain::failed_update_value_object::FailedUpdateValueObject;
pub use core::domain::port_use_enum::PortUseEnum;
pub use core::domain::running_trainer_value_object::RunningTrainerValueObject;
pub use launcher_config::LauncherConfig;

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
