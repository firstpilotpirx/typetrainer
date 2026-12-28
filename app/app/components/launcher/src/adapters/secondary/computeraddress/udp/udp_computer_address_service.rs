//! The addresses of this computer, asked from its network stack.

use std::net::{Ipv4Addr, UdpSocket};

use crate::core::application::computer_address_service::ComputerAddressService;

/// An address of the documentation network and the port that drops everything. Connecting a UDP
/// socket sends nothing; it only picks the way out and so the address of this computer.
const OUTSIDE: (Ipv4Addr, u16) = (Ipv4Addr::new(192, 0, 2, 1), 9);

/// Asks the network stack.
#[derive(Debug)]
pub(crate) struct UdpComputerAddressService;

impl ComputerAddressService for UdpComputerAddressService {
    fn own(&self) -> String {
        Ipv4Addr::LOCALHOST.to_string()
    }

    fn on_network(&self) -> Option<String> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        socket.connect(OUTSIDE).ok()?;
        let address = socket.local_addr().ok()?.ip();
        (!address.is_loopback() && !address.is_unspecified()).then(|| address.to_string())
    }
}

#[cfg(test)]
#[path = "udp_computer_address_service_test.rs"]
mod udp_computer_address_service_test;
