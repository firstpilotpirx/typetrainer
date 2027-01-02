use super::{ChosenTestValueObject, ReviewedTestValueObject};
use crate::core::domain::statistics::chosen_tests_entity::ChosenTestsEntity;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::lib_test::{facts_of, presses, start_of_text};
use crate::{TestEndEnum, TestEndingValueObject};

const GAP_MS: u32 = 100;
/// When the user stopped.
const STOPPED_MS: u32 = 2_900;

fn stopped_test() -> ChosenTestValueObject {
    let ending = TestEndingValueObject {
        ended: TestEndEnum::Stopped,
        elapsed_ms: STOPPED_MS,
    };
    let start = start_of_text("2026-06-30", "their");
    let facts = facts_of(1, &start, presses("their", "thxir", GAP_MS), ending);
    let mut tests = ChosenTestsEntity::new(StatisticsQuestionValueObject::EVERYTHING);
    facts
        .into_iter()
        .find_map(|fact| tests.apply(fact))
        .unwrap()
}

#[test]
fn a_test_has_its_results_beside_its_review() {
    let test = ReviewedTestValueObject::of(&stopped_test());

    assert_eq!(test.started_at.as_str(), "2026-06-30T08:30:00+01:00");
    assert_eq!((test.seconds, test.accuracy), (2, 80_000));
    assert_eq!(test.speed, 4 * 12_000_000 / STOPPED_MS);
    assert_eq!(test.review.mistakes[0].word, "their");
    assert_eq!(test.review.corrections.counted_ms, u64::from(STOPPED_MS));
}
