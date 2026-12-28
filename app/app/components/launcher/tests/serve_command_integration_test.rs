//! `typetrainer serve` on real ports.

#![forbid(unsafe_code)]

#[cfg(test)]
mod support;

use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use axum::Router;
use support::{free_port, start};

const AT_ONCE: Duration = Duration::ZERO;

#[tokio::test]
async fn a_start_prints_its_link_and_ends_with_success_when_stopped() {
    let port = free_port();

    let ended = start(port, "", AT_ONCE, Ok(Router::new())).await;

    assert_eq!((ended.code, ended.err.as_str()), (0, ""));
    assert_eq!(
        ended.out,
        format!("✓ typetrainer 1.2.3 is running: http://127.0.0.1:{port}\nPress Ctrl+C to stop\n")
    );
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
}

#[tokio::test]
async fn a_start_that_cannot_use_its_files_says_why_and_frees_the_port() {
    let port = free_port();

    let ended = start(port, "", AT_ONCE, Err("no words".to_owned())).await;

    assert_eq!(ended.code, 1);
    assert_eq!(
        (ended.out.as_str(), ended.err.as_str()),
        ("", "✗ no words\n")
    );
    assert!(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).is_ok());
}
