//! Why the choices made on the page cannot be kept.

/// The file of the choices cannot be written.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the choices of the page cannot be kept in {file}: {reason}")]
pub struct PageSettingsError {
    pub file: String,
    pub reason: String,
}

#[cfg(test)]
#[path = "page_settings_error_test.rs"]
mod page_settings_error_test;
