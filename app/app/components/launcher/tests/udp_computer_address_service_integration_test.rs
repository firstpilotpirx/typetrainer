//! The addresses of this computer, printed by a start of the trainer.

#![forbid(unsafe_code)]

#[cfg(test)]
mod support;

use std::net::{SocketAddr, UdpSocket};
use std::time::Duration;

use axum::Router;
use support::{free_port, start};

/// Whether a socket of this computer can have the address.
#[cfg(test)]
fn is_own(address: SocketAddr) -> bool {
    UdpSocket::bind((address.ip(), 0)).is_ok()
}

#[tokio::test]
async fn an_open_page_names_an_address_of_this_computer() {
    let port = free_port();

    let ended = start(port, "network: true\n", Duration::ZERO, Ok(Router::new())).await;

    assert_eq!((ended.code, ended.err.as_str()), (0, ""));
    let line = ended.out.lines().nth(1).unwrap();
    match line.strip_prefix("On other devices: http://") {
        Some(address) => {
            let address: SocketAddr = address.parse().unwrap();
            assert!(is_own(address) && !address.ip().is_loopback(), "{line}");
            assert_eq!(address.port(), port);
        }
        None => assert!(line.contains("in no network"), "{line}"),
    }
}
