//! Asks the trainer at a port of this computer about itself.

use async_trait::async_trait;
use tokio::task::spawn_blocking;

use super::status_record::trainer;
use crate::adapters::secondary::portprobe::http::http_port_probe_service::status;
use crate::core::application::running_trainer_service::RunningTrainerService;
use crate::core::domain::running_trainer_value_object::RunningTrainerValueObject;

/// Calls the status of the trainer.
#[derive(Debug)]
pub(crate) struct HttpRunningTrainerService;

#[async_trait]
impl RunningTrainerService for HttpRunningTrainerService {
    async fn find(&self, port: u16) -> Option<RunningTrainerValueObject> {
        let answer = spawn_blocking(move || status(port)).await.ok()?;
        trainer(&answer.ok()?)
    }
}

#[cfg(test)]
#[path = "http_running_trainer_service_test.rs"]
mod http_running_trainer_service_test;
