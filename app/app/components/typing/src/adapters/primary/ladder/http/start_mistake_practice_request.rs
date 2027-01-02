//! What the page sends to start practice of mistakes.

use serde::Deserialize;
use utoipa::ToSchema;

use super::ladder_spot_request::LadderSpotRequest;
use crate::adapters::primary::pagesettings::http::layout_request::LayoutRequest;
use crate::adapters::primary::typingtest::http::start_timed_test_request::REFUSED_LENGTH;
use crate::core::domain::ladder::ladder_choice_enum::LadderChoiceEnum;
use crate::core::domain::ladder::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_length_value_object::TestLengthValueObject;

/// Whose worst mistakes are trained: of letters, combinations and words together, or of one kind.
#[derive(Debug, Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(crate) enum MistakeWishRequest {
    All,
    Letters,
    Combinations,
    Words,
    Numbers,
    Symbols,
}

impl From<MistakeWishRequest> for LadderWishEnum {
    fn from(wish: MistakeWishRequest) -> Self {
        match wish {
            MistakeWishRequest::All => Self::All,
            MistakeWishRequest::Letters => Self::Kind(PracticeKindEnum::Letters),
            MistakeWishRequest::Combinations => Self::Kind(PracticeKindEnum::Combinations),
            MistakeWishRequest::Words => Self::Kind(PracticeKindEnum::Words),
            MistakeWishRequest::Numbers => Self::Kind(PracticeKindEnum::Numbers),
            MistakeWishRequest::Symbols => Self::Kind(PracticeKindEnum::Symbols),
        }
    }
}

/// The wish for practice of mistakes: exactly one of `of` and `spots`.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartMistakePracticeRequest {
    /// How long the practice lasts: 10 to 300.
    #[schema(minimum = 10, maximum = 300)]
    pub(crate) seconds: u16,
    /// The trainer picks the worst mistakes of this choice.
    pub(crate) of: Option<MistakeWishRequest>,
    /// The mistakes to train, each once.
    #[schema(min_items = 1)]
    pub(crate) spots: Option<Vec<LadderSpotRequest>>,
    /// The layout the user chose; QWERTY when it is left out. It matters for letters only.
    #[schema(nullable = false)]
    pub(crate) layout: Option<LayoutRequest>,
}

impl StartMistakePracticeRequest {
    pub(crate) fn meant_layout(&self) -> LayoutEnum {
        LayoutRequest::meant(self.layout)
    }

    /// The length and the mistakes; an error is the reason for the user.
    pub(crate) fn wish(self) -> Result<(TestLengthValueObject, LadderChoiceEnum), &'static str> {
        let length = TestLengthValueObject::from_seconds(self.seconds).ok_or(REFUSED_LENGTH)?;
        let choice = match (self.of, self.spots) {
            (Some(wish), None) => LadderChoiceEnum::Worst(wish.into()),
            (None, Some(spots)) => {
                LadderChoiceEnum::Named(spots.into_iter().map(Into::into).collect())
            }
            (Some(_), Some(_)) | (None, None) => {
                return Err("either of or spots says what to practise");
            }
        };
        Ok((length, choice))
    }
}

#[cfg(test)]
#[path = "start_mistake_practice_request_test.rs"]
mod start_mistake_practice_request_test;
