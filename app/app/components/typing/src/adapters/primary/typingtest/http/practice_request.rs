//! The practice the page asks for.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// What can be trained.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PracticeKindRequest {
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

/// The choice of the user.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct PracticeRequest {
    pub(crate) what: PracticeKindRequest,
    /// The id of a group.
    pub(crate) group: String,
    /// Single items of the group; none for the whole group.
    pub(crate) chosen: Vec<String>,
    /// Words begin with a capital letter now and then; not for numbers and symbols.
    pub(crate) capitals: bool,
}

/// The choice of a practice, nothing for a normal test; an error is the reason for the user.
pub(crate) fn choice(
    request: Option<PracticeRequest>,
) -> Result<Option<PracticeChoiceValueObject>, String> {
    let Some(request) = request else {
        return Ok(None);
    };
    let kind = match request.what {
        PracticeKindRequest::Letters => PracticeKindEnum::Letters,
        PracticeKindRequest::Combinations => PracticeKindEnum::Combinations,
        PracticeKindRequest::Words => PracticeKindEnum::Words,
        PracticeKindRequest::Numbers => PracticeKindEnum::Numbers,
        PracticeKindRequest::Symbols => PracticeKindEnum::Symbols,
    };
    PracticeChoiceValueObject::new(kind, request.group, request.chosen, request.capitals)
        .map(Some)
        .map_err(|error| error.to_string())
}

#[cfg(test)]
#[path = "practice_request_test.rs"]
mod practice_request_test;
