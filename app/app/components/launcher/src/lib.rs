//! Start of the trainer: settings, reuse of a running trainer, page and host check.

#![forbid(unsafe_code)]

mod adapters;
mod core;
mod launcher_config;

pub use core::application::page_source::PageSource;
pub use launcher_config::LauncherConfig;
