//! One group the user can choose.

use serde::Serialize;
use utoipa::ToSchema;

use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;

/// A group of things to train together.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PracticeGroupResponse {
    /// The name of the group in the calls.
    pub(crate) id: String,
    /// Its letters, combinations, digits or symbols; a group of words has none.
    pub(crate) items: Vec<String>,
    /// Whether the word list has a word for it.
    pub(crate) available: bool,
}

impl From<&PracticeGroupValueObject> for PracticeGroupResponse {
    fn from(group: &PracticeGroupValueObject) -> Self {
        Self {
            id: group.id().to_owned(),
            items: group.items().to_vec(),
            available: group.available(),
        }
    }
}

#[cfg(test)]
#[path = "practice_group_response_test.rs"]
mod practice_group_response_test;
