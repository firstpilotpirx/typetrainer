//! `openapi`: writes the description of the calls to the named file, or prints it.

#![forbid(unsafe_code)]

use std::error::Error;

use launcher::LauncherConfig;
use typing::TypingConfig;

fn main() -> Result<(), Box<dyn Error>> {
    let text = LauncherConfig::api()
        .merge_from(TypingConfig::api())
        .to_yaml()?;
    match std::env::args_os().nth(1) {
        Some(file) => std::fs::write(file, text)?,
        None => print!("{text}"),
    }
    Ok(())
}
