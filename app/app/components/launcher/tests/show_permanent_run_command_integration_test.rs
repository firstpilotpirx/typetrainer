//! The commands of the permanent run on a real computer where it is off.

#![cfg(target_os = "macos")]
#![forbid(unsafe_code)]

#[cfg(test)]
#[path = "support/service_home.rs"]
mod service_home;

use service_home::ServiceHome;

const OFF: &str = "● the trainer does not run by itself\nTurn it on: typetrainer service on\n";

#[tokio::test]
async fn a_computer_without_the_job_is_off() {
    let home = ServiceHome::new();
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let command = home
        .launcher()
        .show_permanent_run_command("1.2.3", &home.ports());
    let code = command.run(&mut out, &mut err).await;

    assert_eq!((code, out, err), (0, OFF.into(), Vec::new()));
}

#[tokio::test]
async fn an_update_installs_nothing_there() {
    let home = ServiceHome::new();
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let command = home
        .launcher()
        .update_permanent_run_command("1.2.3", &home.ports());
    let code = command.run(&mut out, &mut err).await;

    assert_eq!((code, out, err), (0, OFF.into(), Vec::new()));
    assert!(!home.file("").exists());
}

#[tokio::test]
async fn turning_off_deletes_what_is_left_over() {
    let home = ServiceHome::new();
    home.ports().programs.install().unwrap();
    let (mut out, mut err) = (Vec::new(), Vec::new());

    let command = home.launcher().turn_off_command("1.2.3", &home.ports());
    let code = command.run(&mut out, &mut err).await;

    let text = "✓ the trainer no longer runs by itself\n";
    assert_eq!((code, out, err), (0, text.into(), Vec::new()));
    assert!(!home.file("").exists());
}
