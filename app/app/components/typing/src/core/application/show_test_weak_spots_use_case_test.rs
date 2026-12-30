use std::sync::{Arc, Mutex};

use super::{ShowTestWeakSpotsUseCase, TestHistoryAggregateRoot, TestIdValueObject};
use crate::lib_test::{Recorded, WHOLE, facts_of, presses, spot_names, start_of_text};

const DAY: &str = "2026-01-31";

#[test]
fn only_the_keys_of_the_test_count() {
    let [first, second, unknown] = [1, 2, 3].map(|id| TestIdValueObject::from_numbers(0, id));
    let facts = |id, typed| {
        facts_of(
            id,
            &start_of_text(DAY, "their"),
            presses("their", typed, 1),
            WHOLE,
        )
    };
    let recorded = [facts(1, "thxir"), facts(2, "their")].concat();
    let mut history = TestHistoryAggregateRoot::default();
    recorded
        .iter()
        .cloned()
        .for_each(|fact| history.apply(fact));
    let journal = Arc::new(Recorded(recorded));
    let show = ShowTestWeakSpotsUseCase::new(Arc::new(Mutex::new(history)), journal);
    let letters = |test| show.execute(test).unwrap().map(|report| report.letters);

    assert_eq!(spot_names(&letters(&first).unwrap()), ["e"]);
    assert_eq!(letters(&second).unwrap().spots(), []);
    assert_eq!(letters(&unknown), None);
}
