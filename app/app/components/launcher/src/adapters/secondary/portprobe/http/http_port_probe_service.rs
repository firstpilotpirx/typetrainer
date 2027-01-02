//! Asks a port of this computer who is there.

use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::Value;
use tokio::task::spawn_blocking;
use ureq::Agent;

use crate::core::application::port_probe_service::PortProbeService;
use crate::core::domain::page_link_value_object::SCHEME;
use crate::core::domain::port_use_enum::PortUseEnum;
use crate::core::domain::trainer_name::TRAINER_NAME;

/// A trainer on this computer answers much faster.
const PATIENCE: Duration = Duration::from_secs(1);
const STATUS_CALL: &str = "/api/status";
/// A status is a short line; more comes from another program.
const LONGEST_STATUS: u64 = 1024;

/// Calls the status of the trainer.
#[derive(Debug)]
pub(crate) struct HttpPortProbeService;

#[async_trait]
impl PortProbeService for HttpPortProbeService {
    async fn probe(&self, port: u16) -> PortUseEnum {
        spawn_blocking(move || who_uses(port))
            .await
            .unwrap_or(PortUseEnum::OtherProgram)
    }
}

fn who_uses(port: u16) -> PortUseEnum {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    match TcpStream::connect_timeout(&address, PATIENCE) {
        Err(error) if error.kind() == ErrorKind::ConnectionRefused => return PortUseEnum::Free,
        Ok(_) | Err(_) => {}
    }
    match status(port) {
        Ok(text) if is_trainer(&text) => PortUseEnum::Trainer,
        Ok(_) | Err(_) => PortUseEnum::OtherProgram,
    }
}

/// Only the name counts: a trainer of another version may say more about itself.
fn is_trainer(status: &str) -> bool {
    serde_json::from_str::<Value>(status).is_ok_and(|status| status["name"] == TRAINER_NAME)
}

/// What the program at a port of this computer answers to the status call.
pub(crate) fn status(port: u16) -> Result<String, ureq::Error> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    // WHY: A proxy of the user's environment would answer for another computer.
    let agent: Agent = Agent::config_builder()
        .timeout_global(Some(PATIENCE))
        .proxy(None)
        .build()
        .into();
    agent
        .get(format!("{SCHEME}://{address}{STATUS_CALL}"))
        .call()?
        .into_body()
        .into_with_config()
        .limit(LONGEST_STATUS)
        .read_to_string()
}

#[cfg(test)]
#[path = "http_port_probe_service_test.rs"]
mod http_port_probe_service_test;
