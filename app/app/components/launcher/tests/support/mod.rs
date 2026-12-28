//! A start of the trainer with real ports.

use std::borrow::Cow;
use std::net::{Ipv4Addr, TcpListener};
use std::time::Duration;

use axum::Router;
use launcher::LauncherConfig;
use tempfile::TempDir;

/// What a start printed and how it ended.
#[derive(Debug)]
pub(crate) struct Ended {
    pub(crate) code: u8,
    pub(crate) out: String,
    pub(crate) err: String,
}

/// A port nobody uses now.
pub(crate) fn free_port() -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.local_addr().unwrap().port()
}

/// Starts the trainer at a port, with more settings, and stops it after a while.
pub(crate) async fn start(
    port: u16,
    settings: &str,
    runs: Duration,
    calls: Result<Router, String>,
) -> Ended {
    let home = TempDir::new().unwrap();
    let file = home.path().join("settings.yaml");
    std::fs::write(&file, format!("port: {port}\n{settings}")).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let page = |_: &str| Some(Cow::Borrowed(b"page".as_slice()));
    let code = LauncherConfig::new(home.path().to_path_buf())
        .serve_command("1.2.3", Some(file))
        .run(
            async |_| Ok(LauncherConfig::trainer("1.2.3", page, calls?)),
            tokio::time::sleep(runs),
            &mut out,
            &mut err,
        )
        .await;
    let text = |bytes| String::from_utf8(bytes).unwrap();
    Ended {
        code,
        out: text(out),
        err: text(err),
    }
}
