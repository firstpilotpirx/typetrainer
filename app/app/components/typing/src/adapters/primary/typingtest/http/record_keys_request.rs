//! What the page sends about once a second.

use serde::Deserialize;
use utoipa::ToSchema;

use super::key_event_request::KeyEventRequest;
use super::started_test_request::StartedTestRequest;
use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;

/// The keys the trainer has not confirmed yet.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct RecordKeysRequest {
    /// Needed until the first keys of the test are accepted.
    pub(crate) start: Option<StartedTestRequest>,
    /// The keys in the order typed.
    pub(crate) keys: Vec<KeyEventRequest>,
}

/// The keys in the order typed.
pub(crate) fn batch(keys: Vec<KeyEventRequest>) -> Result<KeyBatchValueObject, &'static str> {
    let keys = keys
        .into_iter()
        .map(KeyEventValueObject::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    KeyBatchValueObject::from_keys(keys).ok_or("seq rises from key to key")
}

#[cfg(test)]
#[path = "record_keys_request_test.rs"]
mod record_keys_request_test;
