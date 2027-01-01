//! The progress of the weak spots.

use serde::Serialize;
use utoipa::ToSchema;

use super::weak_kind_response::WeakKindResponse;
use crate::core::domain::weakprogress::weak_progress_value_object::WeakProgressValueObject;

/// How the weak letters, combinations and words of a period went, tests and practice together.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakProgressResponse {
    pub(crate) letters: WeakKindResponse,
    pub(crate) combinations: WeakKindResponse,
    pub(crate) words: WeakKindResponse,
}

impl From<WeakProgressValueObject> for WeakProgressResponse {
    fn from(progress: WeakProgressValueObject) -> Self {
        Self {
            letters: progress.letters.into(),
            combinations: progress.combinations.into(),
            words: progress.words.into(),
        }
    }
}

#[cfg(test)]
#[path = "weak_progress_response_test.rs"]
mod weak_progress_response_test;
