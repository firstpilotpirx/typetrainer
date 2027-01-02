//! The new lesson the page gets.

use serde::Serialize;
use utoipa::ToSchema;

use super::lesson_mark_response::LessonMarkResponse;
use crate::adapters::primary::ladder::http::ladder_line_response::LadderLineResponse;
use crate::adapters::primary::ladder::http::ladder_spot_response::LadderSpotResponse;
use crate::adapters::primary::pagesettings::http::page_settings_response::LayoutResponse;
use crate::core::domain::typing_test_entity::TypingTestEntity;

/// A new lesson.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartLessonResponse {
    /// 32 hexadecimal digits.
    #[schema(pattern = "^[0-9a-f]{32}$")]
    pub(crate) id: String,
    /// The most a lesson lasts: 3600. It ends by itself when all its items passed.
    #[schema(minimum = 3_600, maximum = 3_600)]
    pub(crate) seconds: u16,
    /// What is trained, in the order of the turns.
    #[schema(min_items = 1)]
    pub(crate) spots: Vec<LadderSpotResponse>,
    /// The first 3 lines.
    #[schema(min_items = 1)]
    pub(crate) lines: Vec<LadderLineResponse>,
    pub(crate) lesson: LessonMarkResponse,
    /// The layout it was started in; given when a letter is trained.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutResponse>,
}

impl From<&TypingTestEntity> for StartLessonResponse {
    fn from(test: &TypingTestEntity) -> Self {
        let steps = test.steps();
        let spots = steps.into_iter().flat_map(|steps| &steps.spots);
        let lines = steps.into_iter().flat_map(|steps| &steps.lines);
        Self {
            layout: steps.and_then(|steps| steps.layout).map(Into::into),
            lesson: steps.and_then(|steps| steps.lesson.as_ref()).into(),
            spots: spots.map(LadderSpotResponse::from).collect(),
            lines: lines.map(LadderLineResponse::from).collect(),
            seconds: test.length().seconds(),
            id: test.id().as_str().to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "start_lesson_response_test.rs"]
mod start_lesson_response_test;
