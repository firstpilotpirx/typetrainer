use std::net::{IpAddr, Ipv4Addr};

use super::UdpComputerAddressService;
use crate::core::application::computer_address_service::ComputerAddressService as _;

#[test]
fn the_own_address_never_leaves_the_computer() {
    let own: IpAddr = UdpComputerAddressService.own().parse().unwrap();

    assert_eq!(own, Ipv4Addr::LOCALHOST);
}

#[test]
fn the_network_address_is_never_the_own_one() {
    if let Some(address) = UdpComputerAddressService.on_network() {
        let address: IpAddr = address.parse().unwrap();
        assert!(!address.is_loopback(), "{address}");
    }
}
