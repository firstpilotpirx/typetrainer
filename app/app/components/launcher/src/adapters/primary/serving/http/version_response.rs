//! What tells an open page that another version answers.

use serde::Serialize;
use utoipa::ToSchema;

/// The version that answers. Pages of every earlier version read it, so it never gets another field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct VersionResponse {
    /// The version of the program.
    version: String,
}

impl VersionResponse {
    /// The answer of a trainer of this version.
    pub(crate) fn new(version: &str) -> Self {
        Self {
            version: version.to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "version_response_test.rs"]
mod version_response_test;
