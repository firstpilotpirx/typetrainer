//! The review of a test.

use serde::Serialize;
use utoipa::ToSchema;

use super::corrections_response::CorrectionsResponse;
use crate::adapters::primary::typingtest::http::speed_point_response::from_thousandths;
use crate::core::domain::review::marked_run_value_object::MarkedRunValueObject;
use crate::core::domain::review::mistake_value_object::MistakeValueObject;
use crate::core::domain::review::place_mark_enum::PlaceMarkEnum;
use crate::core::domain::review::reviewed_test_value_object::ReviewedTestValueObject;

/// Right at once, wrong at first and right at the end, or wrong at the end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum PlaceMarkResponse {
    Right,
    Corrected,
    Wrong,
}

impl From<PlaceMarkEnum> for PlaceMarkResponse {
    fn from(mark: PlaceMarkEnum) -> Self {
        match mark {
            PlaceMarkEnum::Right => Self::Right,
            PlaceMarkEnum::Corrected => Self::Corrected,
            PlaceMarkEnum::Wrong => Self::Wrong,
        }
    }
}

/// Letters of the text that follow each other and have the same mark.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarkedRunResponse {
    /// The letters as they had to be typed.
    #[schema(min_length = 1)]
    pub(crate) letters: String,
    pub(crate) mark: PlaceMarkResponse,
}

impl From<MarkedRunValueObject> for MarkedRunResponse {
    fn from(run: MarkedRunValueObject) -> Self {
        Self {
            letters: run.letters,
            mark: run.mark.into(),
        }
    }
}

/// One mistake; wrong letters in a row are one.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct ReviewedMistakeResponse {
    /// The word it began in.
    pub(crate) word: String,
    /// The number of its first letter in the word, from 0; after the last one is the space.
    pub(crate) at: u32,
    /// The letters that had to be typed, up to the end of the word.
    #[schema(min_length = 1)]
    pub(crate) needed: String,
    /// The letters typed for them.
    #[schema(min_length = 1)]
    pub(crate) typed: String,
    /// How many letters were erased to correct it.
    pub(crate) erased: u32,
    /// Whether it is right at the end.
    pub(crate) corrected: bool,
}

impl From<MistakeValueObject> for ReviewedMistakeResponse {
    fn from(mistake: MistakeValueObject) -> Self {
        Self {
            word: mistake.word,
            at: mistake.at,
            needed: mistake.needed,
            typed: mistake.typed,
            erased: mistake.erased,
            corrected: mistake.corrected,
        }
    }
}

/// What the user typed in a test and how each mistake ended.
#[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct TestReviewResponse {
    /// The time of its first letter.
    pub(crate) started_at: String,
    /// How long it lasted.
    pub(crate) seconds: u32,
    /// Words per minute.
    #[schema(minimum = 0)]
    pub(crate) speed: f64,
    /// Percent of the letter presses that were right.
    #[schema(minimum = 0, maximum = 100)]
    pub(crate) accuracy: f64,
    pub(crate) corrections: CorrectionsResponse,
    /// The text up to where the user stopped.
    pub(crate) text: Vec<MarkedRunResponse>,
    /// In the order typed.
    pub(crate) mistakes: Vec<ReviewedMistakeResponse>,
}

impl From<ReviewedTestValueObject> for TestReviewResponse {
    fn from(test: ReviewedTestValueObject) -> Self {
        let review = test.review;
        Self {
            started_at: test.started_at.as_str().to_owned(),
            seconds: test.seconds,
            speed: from_thousandths(test.speed),
            accuracy: from_thousandths(test.accuracy),
            corrections: review.corrections.into(),
            text: review.text.into_iter().map(Into::into).collect(),
            mistakes: review.mistakes.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
#[path = "test_review_response_test.rs"]
mod test_review_response_test;
