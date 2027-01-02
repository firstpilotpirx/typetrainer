use std::path::Path;

use super::JobToPlistMapper;

#[test]
fn names_the_program_its_home_and_its_log() {
    let text = JobToPlistMapper {
        name: "trainer",
        home: Path::new("/h/a&b"),
        program: Path::new("/h/a&b/<p>"),
        log: Path::new("/h/log.txt"),
    }
    .text();

    for part in [
        "<key>Label</key>\n    <string>trainer</string>",
        "<string>/h/a&amp;b/&lt;p&gt;</string>\n        <string>serve</string>",
        "<key>HOME</key>\n        <string>/h/a&amp;b</string>",
        "<key>RunAtLoad</key>\n    <true/>",
        "<key>KeepAlive</key>\n    <true/>",
        "<key>StandardErrorPath</key>\n    <string>/h/log.txt</string>",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}
