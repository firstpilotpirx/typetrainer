//! What the user does in a scenario.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use super::ended::Ended;
use super::network::{free_port, own};
use super::start::Start;
use crate::E2eWorld;

/// Where the trainer looks for its settings.
pub(crate) const SETTINGS_FILE: &str = ".config/typetrainer/config.yaml";

impl E2eWorld {
    /// The home folder of the user, new and empty at first.
    pub(crate) fn home(&mut self) -> &Path {
        self.home
            .get_or_insert_with(|| tempfile::tempdir().unwrap())
            .path()
    }

    /// Writes the settings file: a free port and the given lines.
    pub(crate) fn write_settings(&mut self, lines: &str) {
        self.port = free_port();
        let text = format!("port: {}\n{lines}", self.port);
        self.write_file(SETTINGS_FILE, &text);
    }

    /// Writes a file in the home folder.
    pub(crate) fn write_file(&mut self, name: &str, text: &str) -> PathBuf {
        let file = self.home().join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, text).unwrap();
        file
    }

    /// Starts the trainer; without settings it gets a file with a free port first.
    pub(crate) async fn start_trainer(&mut self) {
        if self.port == 0 {
            self.write_settings("");
        }
        self.start_with(&[]).await;
    }

    /// Starts the trainer with these arguments.
    pub(crate) async fn start_with(&mut self, arguments: &[&str]) {
        let start = Start::of(self.home(), arguments).await;
        self.starts.push(start);
    }

    /// Runs the statistics command with these arguments.
    pub(crate) async fn ask_statistics(&mut self, arguments: &[&str]) {
        let ended = Ended::of(self.home(), "stats", arguments).await;
        self.commands.push(ended);
    }

    /// The last start of the trainer.
    pub(crate) fn last_start(&mut self) -> &mut Start {
        self.starts.last_mut().expect("a start of the trainer")
    }

    /// Fails unless the last start printed that it runs at its own address.
    pub(crate) fn assert_running(&mut self) {
        let link = format!("is running: http://127.0.0.1:{}\n", self.port);
        let start = self.last_start();
        let (printed, errors) = (&start.printed, &start.errors);
        assert!(printed.contains(&link), "{printed}{errors}");
    }

    /// Where the trainer answers on this computer.
    pub(crate) fn address(&self) -> SocketAddr {
        own(self.port)
    }
}
