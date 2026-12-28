//! Who is at the port, asked by a start of the trainer.

#![forbid(unsafe_code)]

#[cfg(test)]
mod support;

use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use axum::Router;
use axum::routing::get;
use support::{free_port, start};

const AT_ONCE: Duration = Duration::ZERO;
const A_WHILE: Duration = Duration::from_secs(2);

#[tokio::test]
async fn a_running_trainer_is_reused() {
    let port = free_port();
    let second = async {
        tokio::time::sleep(A_WHILE / 2).await;
        start(port, "", AT_ONCE, Err("not built".to_owned())).await
    };

    let (first, second) = tokio::join!(start(port, "", A_WHILE, Ok(Router::new())), second);

    assert_eq!((first.code, second.code), (0, 0));
    assert_eq!(
        second.out,
        format!("● already running: http://127.0.0.1:{port}\n")
    );
}

#[tokio::test]
async fn a_program_with_other_answers_keeps_its_port() {
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .unwrap();
    let port = listener.local_addr().unwrap().port();
    let routes = Router::new().route("/api/status", get(|| async { "hello" }));
    let program = tokio::spawn(async move { axum::serve(listener, routes).await });

    let ended = start(port, "", AT_ONCE, Ok(Router::new())).await;
    program.abort();

    assert_eq!(ended.code, 1);
    assert!(ended.err.contains("is used by another program"));
}

#[tokio::test]
async fn a_silent_program_keeps_its_port() {
    let silent = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = silent.local_addr().unwrap().port();

    let ended = start(port, "", AT_ONCE, Ok(Router::new())).await;

    assert_eq!(ended.code, 1);
    assert!(ended.err.contains(&format!("port {port} is used")));
}
