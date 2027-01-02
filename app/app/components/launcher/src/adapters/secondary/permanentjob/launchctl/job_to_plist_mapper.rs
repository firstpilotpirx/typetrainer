//! The job file of launchd.

use std::path::Path;

/// What launchd is asked to keep running.
#[derive(Debug)]
pub(crate) struct JobToPlistMapper<'a> {
    pub(crate) name: &'a str,
    pub(crate) home: &'a Path,
    pub(crate) program: &'a Path,
    pub(crate) log: &'a Path,
}

impl JobToPlistMapper<'_> {
    /// Starts the trainer at every login and again whenever it ends.
    pub(crate) fn text(&self) -> String {
        let (name, home) = (escaped(self.name), path(self.home));
        let (program, log) = (path(self.program), path(self.log));
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{name}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
        <string>serve</string>
    </array>
    <key>EnvironmentVariables</key>
    <dict>
        <key>HOME</key>
        <string>{home}</string>
    </dict>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{log}</string>
    <key>StandardErrorPath</key>
    <string>{log}</string>
</dict>
</plist>
"#
        )
    }
}

fn path(path: &Path) -> String {
    escaped(&path.to_string_lossy())
}

fn escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
#[path = "job_to_plist_mapper_test.rs"]
mod job_to_plist_mapper_test;
