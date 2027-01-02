//! The new practice of mistakes the page gets.

use serde::Serialize;
use utoipa::ToSchema;

use super::ladder_line_response::LadderLineResponse;
use super::ladder_spot_response::LadderSpotResponse;
use crate::adapters::primary::pagesettings::http::page_settings_response::LayoutResponse;
use crate::core::domain::typing_test_entity::TypingTestEntity;

/// A new practice of mistakes.
#[derive(Debug, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartMistakePracticeResponse {
    /// 32 hexadecimal digits.
    #[schema(pattern = "^[0-9a-f]{32}$")]
    pub(crate) id: String,
    /// How long the practice lasts: 10 to 300.
    #[schema(minimum = 10, maximum = 300)]
    pub(crate) seconds: u16,
    /// Every trained mistake in the order of the turns.
    #[schema(min_items = 1)]
    pub(crate) spots: Vec<LadderSpotResponse>,
    /// The first 3 lines.
    #[schema(min_items = 1)]
    pub(crate) lines: Vec<LadderLineResponse>,
    /// The layout it was started in; given when a letter is trained.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutResponse>,
}

impl From<&TypingTestEntity> for StartMistakePracticeResponse {
    fn from(test: &TypingTestEntity) -> Self {
        let spots = test.steps().into_iter().flat_map(|steps| &steps.spots);
        let lines = test.steps().into_iter().flat_map(|steps| &steps.lines);
        Self {
            id: test.id().as_str().to_owned(),
            seconds: test.length().seconds(),
            spots: spots.map(LadderSpotResponse::from).collect(),
            lines: lines.map(LadderLineResponse::from).collect(),
            layout: test.steps().and_then(|steps| steps.layout).map(Into::into),
        }
    }
}

#[cfg(test)]
#[path = "start_mistake_practice_response_test.rs"]
mod start_mistake_practice_response_test;
