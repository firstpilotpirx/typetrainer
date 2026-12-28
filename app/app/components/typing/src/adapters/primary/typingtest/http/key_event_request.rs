//! One key the page sends.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

/// A key goes down or up.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum KeyKindRequest {
    Press,
    Release,
}

/// A press or a release inside a test.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct KeyEventRequest {
    /// The number of the event in its test.
    pub(crate) seq: u32,
    pub(crate) kind: KeyKindRequest,
    /// Milliseconds since the first letter.
    pub(crate) at_ms: u32,
    /// The letter of the text at this place.
    #[schema(min_length = 1, max_length = 1)]
    pub(crate) expected: String,
    /// One letter, or the name of a key.
    #[schema(pattern = "^(.|Backspace|Dead|Shift|Control|Alt|Meta|Other)$")]
    pub(crate) typed: String,
    /// The index of the word in the test.
    pub(crate) word: u32,
    /// The place in the word; the space after it is the last one.
    pub(crate) position: u32,
    /// The press types again a place that held a mistake.
    pub(crate) correction: bool,
}

impl TryFrom<KeyEventRequest> for KeyEventValueObject {
    type Error = &'static str;

    fn try_from(request: KeyEventRequest) -> Result<Self, Self::Error> {
        let mut expected = request.expected.chars();
        let (Some(letter), None) = (expected.next(), expected.next()) else {
            return Err("expected is one letter");
        };
        Ok(Self {
            seq: request.seq,
            kind: match request.kind {
                KeyKindRequest::Press => KeyKindEnum::Press,
                KeyKindRequest::Release => KeyKindEnum::Release,
            },
            at_ms: request.at_ms,
            expected: letter,
            typed: TypedKeyValueObject::from_text(&request.typed)
                .ok_or("typed is one letter or the name of a key")?,
            place: KeyPlaceValueObject {
                word: request.word,
                position: request.position,
            },
            correction: request.correction,
        })
    }
}

#[cfg(test)]
#[path = "key_event_request_test.rs"]
mod key_event_request_test;
