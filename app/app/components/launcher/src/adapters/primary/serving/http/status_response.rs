//! What tells the trainer from another program.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::trainer_name::TRAINER_NAME;

/// The program that answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StatusResponse {
    /// Always `typetrainer`.
    name: &'static str,
    /// The version of the program.
    version: String,
    /// Whether someone typed in the last 30 seconds.
    typing: bool,
}

impl StatusResponse {
    /// The status of a trainer of this version.
    pub(crate) fn new(version: &str, typing: bool) -> Self {
        Self {
            name: TRAINER_NAME,
            version: version.to_owned(),
            typing,
        }
    }
}

#[cfg(test)]
#[path = "status_response_test.rs"]
mod status_response_test;
