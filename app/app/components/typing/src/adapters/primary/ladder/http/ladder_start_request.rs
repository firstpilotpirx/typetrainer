//! The practice by steps the page shows, sent with its first keys.

use serde::Deserialize;
use utoipa::ToSchema;

use super::ladder_line_request::LadderLineRequest;
use super::ladder_spot_request::LadderSpotRequest;
use super::lesson_mark_request::LessonMarkRequest;
use crate::adapters::primary::pagesettings::http::change_page_settings_request::LayoutRequest;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_error::PracticeError;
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
    /// Only for a lesson.
    pub(crate) lesson: Option<LessonMarkRequest>,
    /// The layout the trainer gave.
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutRequest>,
}

/// The steps of a text of these words, nothing for any other test; an error is the reason for the
/// user.
pub(crate) fn steps(
    request: Option<LadderStartRequest>,
    words: &[String],
) -> Result<Option<LadderStartValueObject>, String> {
    let Some(request) = request else {
        return Ok(None);
    };
    let spots = request.spots.into_iter().map(SpotKeyValueObject::from);
    let lines = request.lines.into_iter().map(LadderLineValueObject::from);
    let steps = LadderStartValueObject {
        spots: spots.collect(),
        lines: lines.collect(),
        lesson: request.lesson.map(Into::into),
        layout: None,
    };
    let steps = steps.in_layout(request.layout.map(LayoutEnum::from));
    if steps.words() != words {
        return Err("words are the words of the lines of steps".to_owned());
    }
    let mut lines = steps.lines.iter();
    if !lines.all(|line| steps.spots.contains(&line.spot)) {
        return Err("every line of steps trains one of its spots".to_owned());
    }
    checked_lesson(steps)
}

/// Refuses a lesson of several kinds or with capital letters its kind has not.
fn checked_lesson(steps: LadderStartValueObject) -> Result<Option<LadderStartValueObject>, String> {
    let Some(lesson) = &steps.lesson else {
        return Ok(Some(steps));
    };
    let mut kinds = steps.spots.iter().map(|spot| spot.kind);
    let first = kinds.next();
    if kinds.any(|kind| Some(kind) != first) {
        return Err("the spots of a lesson are of one kind".to_owned());
    }
    if lesson.capitals && first.is_some_and(|kind| !kind.has_capitals()) {
        return Err(PracticeError::NoCapitals.to_string());
    }
    Ok(Some(steps))
}

#[cfg(test)]
#[path = "ladder_start_request_test.rs"]
mod ladder_start_request_test;
