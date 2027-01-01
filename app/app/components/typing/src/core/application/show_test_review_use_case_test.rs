use std::sync::{Arc, Mutex};

use super::{ShowTestReviewUseCase, TestHistoryAggregateRoot, TestIdValueObject};
use crate::lib_test::{Recorded, WHOLE, facts_of, presses, start_of_text};

#[test]
fn only_a_finished_test_has_a_review_and_only_its_keys_count() {
    let facts = |id, typed| {
        let start = start_of_text("2026-01-31", "their");
        facts_of(id, &start, presses("their", typed, 1), WHOLE)
    };
    let mut recorded = [facts(1, "thxir"), facts(2, "their"), facts(3, "their")].concat();
    recorded.pop();
    let mut history = TestHistoryAggregateRoot::default();
    recorded
        .iter()
        .cloned()
        .for_each(|fact| history.apply(fact));
    let journal = Arc::new(Recorded(recorded));
    let show = ShowTestReviewUseCase::new(Arc::new(Mutex::new(history)), journal);

    let mistakes = [1, 2, 3, 4].map(|id| {
        let test = TestIdValueObject::from_numbers(0, id);
        let reviewed = show.execute(&test).unwrap();
        reviewed.map(|reviewed| reviewed.review.mistakes.len())
    });

    assert_eq!(mistakes, [Some(1), Some(0), None, None]);
}
