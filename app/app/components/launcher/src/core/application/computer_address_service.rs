//! The addresses of this computer.

/// Knows where this computer is reached.
#[cfg_attr(test, mockall::automock)]
pub(crate) trait ComputerAddressService: Send + Sync {
    /// The address only this computer can use.
    fn own(&self) -> String;

    /// The address other devices of the local network use; nothing without a network.
    fn on_network(&self) -> Option<String>;
}
