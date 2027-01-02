//! `typetrainer service on` on a real computer, up to the busy port.

#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use std::net::{Ipv4Addr, TcpListener};

use service_home::ServiceHome;

#[tokio::test]
async fn a_busy_port_leaves_the_computer_as_it_was() {
    let home = ServiceHome::new();
    let busy = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = busy.local_addr().unwrap().port();
    let folder = home.folder.path().join(".config/typetrainer");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("config.yaml"), format!("port: {port}\n")).unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let command = home.launcher().turn_on_command("1.2.3", &home.ports());
    let code = command.run(&mut out, &mut err).await;

    assert_eq!((code, out), (1, Vec::new()));
    let err = String::from_utf8(err).unwrap();
    let reason = if cfg!(target_os = "macos") {
        format!("✗ port {port} is used by another program\n")
    } else {
        "✗ the permanent run needs macOS\n".to_owned()
    };
    assert!(err.starts_with(&reason), "{err}");
    assert!(!home.file("").exists());
}
