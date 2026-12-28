//! Who is at a port.

use async_trait::async_trait;

use crate::core::domain::port_use_enum::PortUseEnum;

/// Finds out who uses a port of this computer.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub(crate) trait PortProbeService: Send + Sync {
    async fn probe(&self, port: u16) -> PortUseEnum;
}
