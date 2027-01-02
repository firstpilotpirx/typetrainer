//! What a trainer answers to the status call.

use serde_json::Value;

use crate::core::domain::running_trainer_value_object::RunningTrainerValueObject;
use crate::core::domain::trainer_name::TRAINER_NAME;

/// The trainer behind this answer. One of another version may say more about itself, and one
/// before 0.12 does not tell whether someone types.
pub(super) fn trainer(answer: &str) -> Option<RunningTrainerValueObject> {
    let status: Value = serde_json::from_str(answer).ok()?;
    if status["name"] != TRAINER_NAME {
        return None;
    }
    Some(RunningTrainerValueObject {
        version: status["version"].as_str()?.to_owned(),
        typing: status["typing"].as_bool().unwrap_or_default(),
    })
}

#[cfg(test)]
#[path = "status_record_test.rs"]
mod status_record_test;
