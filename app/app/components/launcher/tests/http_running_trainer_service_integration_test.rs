//! A real trainer asked about itself.

#![forbid(unsafe_code)]

use std::borrow::Cow;
use std::net::Ipv4Addr;

use axum::Router;
use launcher::{LauncherConfig, RunningTrainerValueObject};
use tokio::net::TcpListener;

/// The trainer at a port that serves these routes.
#[cfg(test)]
async fn found(routes: Router) -> Option<RunningTrainerValueObject> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move { axum::serve(listener, routes).await });
    let home = tempfile::tempdir().unwrap();
    let launcher = LauncherConfig::new(home.path().to_path_buf());
    let ports = launcher.permanent_run_ports("typetrainer-test", home.path().join("program"));
    let found = ports.trainers.find(port).await;
    server.abort();
    found
}

#[tokio::test]
async fn a_trainer_tells_its_version_and_that_nobody_types() {
    let page = |_: &str| Some(Cow::Borrowed(b"page".as_slice()));

    let trainer = found(LauncherConfig::trainer("1.2.3", page, Router::new())).await;

    assert_eq!(
        trainer,
        Some(RunningTrainerValueObject {
            version: "1.2.3".to_owned(),
            typing: false,
        })
    );
}

#[tokio::test]
async fn another_program_is_no_trainer() {
    assert_eq!(found(Router::new()).await, None);
}
