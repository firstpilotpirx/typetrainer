//! Watches the built page, so a new page always gets into the program.

#![forbid(unsafe_code)]

use std::path::Path;

const PAGE: &str = "../../../../frontend/frontend/dist";

fn main() -> Result<(), String> {
    println!("cargo::rerun-if-changed={PAGE}");
    let release = std::env::var("PROFILE").is_ok_and(|profile| profile == "release");
    if release && !Path::new(PAGE).join("index.html").exists() {
        return Err("the page is not built: run `just build`".to_owned());
    }
    Ok(())
}
