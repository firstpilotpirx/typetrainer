//! The failed update as it is written.

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;

/// The version, the time as text and the last lines of the version.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FailedUpdateRecord {
    version: String,
    time: String,
    reason: Vec<String>,
}

impl From<&FailedUpdateValueObject> for FailedUpdateRecord {
    fn from(failed: &FailedUpdateValueObject) -> Self {
        Self {
            version: failed.version.clone(),
            time: failed.time.to_string(),
            reason: failed.reason.clone(),
        }
    }
}

impl TryFrom<FailedUpdateRecord> for FailedUpdateValueObject {
    type Error = jiff::Error;

    fn try_from(record: FailedUpdateRecord) -> Result<Self, Self::Error> {
        Ok(Self {
            version: record.version,
            time: record.time.parse::<Timestamp>()?,
            reason: record.reason,
        })
    }
}

#[cfg(test)]
#[path = "failed_update_record_test.rs"]
mod failed_update_record_test;
