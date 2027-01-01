//! The practice by steps the page shows, sent with its first keys.

use serde::Deserialize;
use utoipa::ToSchema;

use super::ladder_line_request::LadderLineRequest;
use super::ladder_spot_request::LadderSpotRequest;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The mistakes and the lines the trainer gave.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct LadderStartRequest {
    /// Every trained mistake in the order of the turns.
    #[schema(min_items = 1)]
    pub(crate) spots: Vec<LadderSpotRequest>,
    #[schema(min_items = 1)]
    pub(crate) lines: Vec<LadderLineRequest>,
}

/// The steps of a text of these words, nothing for any other test; an error is the reason for the
/// user.
pub(crate) fn steps(
    request: Option<LadderStartRequest>,
    words: &[String],
) -> Result<Option<LadderStartValueObject>, &'static str> {
    let Some(request) = request else {
        return Ok(None);
    };
    let spots = request.spots.into_iter().map(SpotKeyValueObject::from);
    let lines = request.lines.into_iter().map(LadderLineValueObject::from);
    let steps = LadderStartValueObject {
        spots: spots.collect(),
        lines: lines.collect(),
        lesson: None,
    };
    if steps.words() != words {
        return Err("words are the words of the lines of steps");
    }
    let mut lines = steps.lines.iter();
    if !lines.all(|line| steps.spots.contains(&line.spot)) {
        return Err("every line of steps trains one of its spots");
    }
    Ok(Some(steps))
}

#[cfg(test)]
#[path = "ladder_start_request_test.rs"]
mod ladder_start_request_test;
