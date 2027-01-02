//! A home folder of its own for the permanent run, and a job of its own.

use std::path::PathBuf;
use std::process::Command;

use launcher::{LauncherConfig, PermanentRunPorts};
use tempfile::TempDir;

/// The home folder and the job; dropping it unloads the job, after a failed test too.
#[derive(Debug)]
pub(crate) struct ServiceHome {
    pub(crate) folder: TempDir,
    pub(crate) job: String,
}

impl ServiceHome {
    pub(crate) fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let own = folder.path().file_name().unwrap().to_str().unwrap();
        let job = format!("typetrainer-test{}", own.replace('.', "-"));
        std::fs::write(folder.path().join("program"), "first").unwrap();
        Self { folder, job }
    }

    pub(crate) fn launcher(&self) -> LauncherConfig {
        LauncherConfig::new(self.folder.path().to_path_buf())
    }

    /// The ports of a permanent run of the file `program`.
    pub(crate) fn ports(&self) -> PermanentRunPorts {
        let program = self.folder.path().join("program");
        self.launcher().permanent_run_ports(&self.job, program)
    }

    /// A file of the permanent run.
    pub(crate) fn file(&self, name: &str) -> PathBuf {
        let folder = ".local/share/typetrainer/service";
        self.folder.path().join(folder).join(name)
    }
}

impl Drop for ServiceHome {
    fn drop(&mut self) {
        // WHY: Most tests load no job; then the command has nothing to do and says so.
        let _ = Command::new("launchctl")
            .args(["remove", &self.job])
            .output();
    }
}
