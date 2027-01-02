use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{ExitStatus, Output};

use super::{LaunchctlPermanentJobService, said};

#[test]
fn the_job_file_has_the_name_of_the_job() {
    let home = Path::new("/h");
    let log = Path::new("/h/log.txt");
    let job = LaunchctlPermanentJobService::new(home, "trainer-test", PathBuf::from("/h/p"), log);

    assert_eq!(
        job.job_file(),
        Path::new("/h/Library/LaunchAgents/trainer-test.plist")
    );
}

#[test]
fn passes_on_what_the_system_said() {
    let answer = Output {
        status: ExitStatus::from_raw(1),
        stdout: Vec::new(),
        stderr: b"Bootstrap failed: 5\n".to_vec(),
    };

    assert_eq!(
        said(&answer).to_string(),
        "launchctl failed: Bootstrap failed: 5"
    );
}
