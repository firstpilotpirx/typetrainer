//! The job of the trainer in launchd, the service manager of macOS.

use std::ffi::OsStr;
use std::io::{self, ErrorKind};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Duration;

use async_trait::async_trait;

use super::job_to_plist_mapper::JobToPlistMapper;
use crate::core::application::permanent_job_service::PermanentJobService;
use crate::core::application::permanent_run_error::PermanentRunError;

const LAUNCHCTL: &str = "launchctl";
const JOB_FOLDER: &str = "Library/LaunchAgents";
/// The answer about a job that is not loaded.
const NOT_LOADED: i32 = 113;
/// How often a job is looked at until it is gone, and how long after each other. The system itself
/// ends a program that goes on after 20 seconds.
const LOOKS: usize = 300;
const NEXT_LOOK: Duration = Duration::from_millis(100);

/// Loads and unloads the job with `launchctl`.
#[derive(Debug)]
pub(crate) struct LaunchctlPermanentJobService {
    name: String,
    home: PathBuf,
    program: PathBuf,
    log: PathBuf,
}

impl LaunchctlPermanentJobService {
    /// The job `name` of the user with this home folder: it runs `program` and writes its output
    /// to `log`.
    pub(crate) fn new(home: &Path, name: &str, program: PathBuf, log: &Path) -> Self {
        Self {
            name: name.to_owned(),
            home: home.to_path_buf(),
            program,
            log: log.to_path_buf(),
        }
    }

    fn job_file(&self) -> PathBuf {
        self.home
            .join(JOB_FOLDER)
            .join(format!("{}.plist", self.name))
    }

    /// The jobs of the user's own login; the user owns the home folder.
    fn domain(&self) -> Result<String, PermanentRunError> {
        let user = std::fs::metadata(&self.home).map_err(|error| refused(&self.home, &error))?;
        Ok(format!("gui/{}", user.uid()))
    }

    fn job(&self) -> Result<String, PermanentRunError> {
        Ok(format!("{}/{}", self.domain()?, self.name))
    }

    fn write_job_file(&self) -> io::Result<()> {
        std::fs::create_dir_all(self.home.join(JOB_FOLDER))?;
        let job = JobToPlistMapper {
            name: &self.name,
            home: &self.home,
            program: &self.program,
            log: &self.log,
        };
        std::fs::write(self.job_file(), job.text())
    }

    /// Whether the unloaded job is gone in time, and its program with it.
    async fn ends(&self) -> Result<bool, PermanentRunError> {
        for _ in 0..LOOKS {
            if !self.is_on()? {
                return Ok(true);
            }
            tokio::time::sleep(NEXT_LOOK).await;
        }
        Ok(false)
    }
}

#[async_trait]
impl PermanentJobService for LaunchctlPermanentJobService {
    fn is_supported(&self) -> bool {
        cfg!(target_os = "macos")
    }

    fn is_on(&self) -> Result<bool, PermanentRunError> {
        let answer = launchctl(&["print".as_ref(), self.job()?.as_ref()])?;
        match answer.status.code() {
            Some(0) => Ok(true),
            Some(NOT_LOADED) => Ok(false),
            _ => Err(said(&answer)),
        }
    }

    fn start(&self) -> Result<(), PermanentRunError> {
        let file = self.job_file();
        self.write_job_file()
            .map_err(|error| refused(&file, &error))?;
        let answer = launchctl(&[
            "bootstrap".as_ref(),
            self.domain()?.as_ref(),
            file.as_os_str(),
        ])?;
        if answer.status.success() {
            Ok(())
        } else {
            Err(said(&answer))
        }
    }

    async fn stop(&self) -> Result<(), PermanentRunError> {
        if self.is_on()? {
            let answer = launchctl(&["bootout".as_ref(), self.job()?.as_ref()])?;
            if !self.ends().await? {
                return Err(said(&answer));
            }
        }
        let file = self.job_file();
        match std::fs::remove_file(&file) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(refused(&file, &error)),
            Ok(()) | Err(_) => Ok(()),
        }
    }
}

fn launchctl(arguments: &[&OsStr]) -> Result<Output, PermanentRunError> {
    Command::new(LAUNCHCTL)
        .args(arguments)
        .output()
        .map_err(|error| refused(Path::new(LAUNCHCTL), &error))
}

fn said(answer: &Output) -> PermanentRunError {
    let text = String::from_utf8_lossy(&answer.stderr);
    PermanentRunError::Refused(format!("{LAUNCHCTL} failed: {}", text.trim()))
}

fn refused(file: &Path, error: &io::Error) -> PermanentRunError {
    PermanentRunError::Refused(format!("{} cannot be used: {error}", file.display()))
}

#[cfg(test)]
#[path = "launchctl_permanent_job_service_test.rs"]
mod launchctl_permanent_job_service_test;
