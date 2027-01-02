//! The test the page shows, sent with its first keys.

use serde::Deserialize;
use utoipa::ToSchema;

use super::practice_request::{PracticeRequest, choice};
use super::start_timed_test_request::REFUSED_LENGTH;
use crate::adapters::primary::ladder::http::ladder_start_request::{LadderStartRequest, steps};
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;

/// What the trainer needs to know of a test it may have forgotten.
#[derive(Debug, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartedTestRequest {
    /// How long the test lasts: 10 to 300, or 3600 for a lesson.
    #[schema(minimum = 10, maximum = 3_600)]
    pub(crate) seconds: u16,
    /// The text, word by word.
    #[schema(min_items = 1)]
    pub(crate) words: Vec<String>,
    /// The date and time of the first letter with the offset of the time zone.
    #[schema(format = DateTime)]
    pub(crate) started_at: String,
    /// What is trained; left out for a normal test.
    pub(crate) practice: Option<PracticeRequest>,
    /// The mistakes and lines of practice of mistakes, instead of `practice`; `words` are the words
    /// of these lines.
    pub(crate) steps: Option<LadderStartRequest>,
}

impl TryFrom<StartedTestRequest> for TestStartValueObject {
    type Error = String;

    fn try_from(request: StartedTestRequest) -> Result<Self, Self::Error> {
        if request.words.is_empty() {
            return Err("words holds the words of the test".to_owned());
        }
        let (practice, steps) = trained(request.practice, request.steps, &request.words)?;
        let is_lesson = steps
            .as_ref()
            .is_some_and(LadderStartValueObject::is_lesson);
        let (length, started_at) =
            length_and_time(request.seconds, is_lesson, &request.started_at)?;
        Ok(Self {
            length,
            started_at,
            words: TestWordsValueObject::new(request.words),
            practice,
            steps,
        })
    }
}

/// What practice trains: a choice or mistakes by steps, never both; a normal test has neither.
fn trained(
    practice: Option<PracticeRequest>,
    by_steps: Option<LadderStartRequest>,
    words: &[String],
) -> Result<
    (
        Option<PracticeChoiceValueObject>,
        Option<LadderStartValueObject>,
    ),
    String,
> {
    if practice.is_some() && by_steps.is_some() {
        return Err("a test has either practice or steps".to_owned());
    }
    Ok((choice(practice)?, steps(by_steps, words)?))
}

fn length_and_time(
    seconds: u16,
    is_lesson: bool,
    started_at: &str,
) -> Result<(TestLengthValueObject, StartTimeValueObject), &'static str> {
    let length = TestLengthValueObject::of_start(seconds, is_lesson).ok_or(REFUSED_LENGTH)?;
    let time = StartTimeValueObject::from_text(started_at)
        .ok_or("started_at is a date and time with an offset")?;
    Ok((length, time))
}

#[cfg(test)]
#[path = "started_test_request_test.rs"]
mod started_test_request_test;
