//! The job of the trainer in the real launchd, under a name of its own.

#![cfg(target_os = "macos")]
#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::time::Duration;

use service_home::ServiceHome;

const PROGRAM: &str = "#!/bin/sh\necho \"$1 in $HOME\"\nexec sleep 100\n";
const LOOKS: usize = 100;
const A_MOMENT: Duration = Duration::from_millis(100);

/// What the started program printed.
#[cfg(test)]
async fn printed(log: &Path) -> String {
    for _ in 0..LOOKS {
        let text = std::fs::read_to_string(log).unwrap_or_default();
        if !text.is_empty() {
            return text;
        }
        tokio::time::sleep(A_MOMENT).await;
    }
    String::new()
}

/// A program that runs until it is ended.
#[cfg(test)]
fn install(home: &ServiceHome) {
    let program = home.folder.path().join("program");
    std::fs::write(&program, PROGRAM).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    home.ports().programs.install().unwrap();
}

#[tokio::test]
async fn runs_the_installed_program_until_it_is_stopped() {
    let home = ServiceHome::new();
    install(&home);
    let job = home.ports().job;
    assert_eq!(job.is_on(), Ok(false));

    job.start().unwrap();

    assert_eq!(job.is_on(), Ok(true));
    let folder = home.folder.path().display();
    assert_eq!(
        printed(&home.file("log.txt")).await,
        format!("serve in {folder}\n")
    );

    job.stop().await.unwrap();
    assert_eq!(job.is_on(), Ok(false));
    let job_file = format!("Library/LaunchAgents/{}.plist", home.job);
    assert!(!home.folder.path().join(job_file).exists());
    job.stop().await.unwrap();
}

#[tokio::test]
async fn asks_for_a_start_after_a_login_and_after_a_crash() {
    let home = ServiceHome::new();
    install(&home);
    home.ports().job.start().unwrap();
    let job_file = format!("Library/LaunchAgents/{}.plist", home.job);

    let text = std::fs::read_to_string(home.folder.path().join(job_file)).unwrap();

    for key in ["RunAtLoad", "KeepAlive"] {
        let on = format!("<key>{key}</key>\n    <true/>");
        assert!(text.contains(&on), "{text}");
    }
}

#[tokio::test]
async fn starts_anew_at_once() {
    let home = ServiceHome::new();
    install(&home);
    let ports = home.ports();
    ports.job.start().unwrap();
    assert_ne!(printed(&home.file("log.txt")).await, "");

    ports.job.stop().await.unwrap();
    ports.log.empty().unwrap();
    ports.job.start().unwrap();

    assert_ne!(printed(&home.file("log.txt")).await, "");
}
