//! What the page sends to start a lesson.

use serde::Deserialize;
use utoipa::ToSchema;

use crate::adapters::primary::pagesettings::http::layout_request::LayoutRequest;
use crate::adapters::primary::typingtest::http::practice_request::PracticeKindRequest;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::lesson::lesson_choice_enum::LessonChoiceEnum;

/// The wish for a lesson: exactly one of `items` and `mix`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartLessonRequest {
    pub(crate) what: PracticeKindRequest,
    /// The single letters, combinations, words, digits or symbols to type together, each once.
    #[schema(min_items = 1)]
    pub(crate) items: Option<Vec<String>>,
    /// The id of a group.
    pub(crate) mix: Option<String>,
    /// Words begin with a capital letter now and then; not for numbers and symbols.
    #[serde(default)]
    pub(crate) capitals: bool,
    /// The layout the user chose; QWERTY when it is left out. It matters for letters only.
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutRequest>,
}

impl StartLessonRequest {
    pub(crate) fn meant_layout(&self) -> LayoutEnum {
        LayoutRequest::meant(self.layout)
    }

    /// Which lesson it is; an error is the reason for the user.
    pub(crate) fn choice(self) -> Result<LessonChoiceEnum, &'static str> {
        match (self.items, self.mix) {
            (Some(items), None) => Ok(LessonChoiceEnum::Items(items)),
            (None, Some(mix)) => Ok(LessonChoiceEnum::Mix(mix)),
            (Some(_), Some(_)) | (None, None) => Err("either items or mix says what to learn"),
        }
    }
}

#[cfg(test)]
#[path = "start_lesson_request_test.rs"]
mod start_lesson_request_test;
