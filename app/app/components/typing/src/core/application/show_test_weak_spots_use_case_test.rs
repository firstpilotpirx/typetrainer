use std::sync::{Arc, Mutex};

use super::{
    JournalError, JournalRecordEnum, JournalRepository, ShowTestWeakSpotsUseCase,
    TestHistoryAggregateRoot, TestIdValueObject,
};
use crate::lib_test::{WHOLE, presses, spot_names, start_of_text};

const DAY: &str = "2026-01-31";

#[derive(Debug)]
struct Recorded(Vec<JournalRecordEnum>);

impl JournalRepository for Recorded {
    fn replay(&self, show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        self.0.iter().cloned().for_each(show);
        Ok(())
    }

    fn append(&self, _records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        Ok(())
    }
}

/// The facts of a finished test of one word.
fn facts(test: &TestIdValueObject, typed: &str) -> Vec<JournalRecordEnum> {
    let keys = presses("their", typed, 1).into_iter();
    let keys = keys.map(|key| JournalRecordEnum::Key {
        test: test.clone(),
        key,
    });
    let mut facts = vec![JournalRecordEnum::TestStarted {
        test: test.clone(),
        start: start_of_text(DAY, "their"),
    }];
    facts.extend(keys);
    facts.push(JournalRecordEnum::TestFinished {
        test: test.clone(),
        ending: WHOLE,
    });
    facts
}

#[test]
fn only_the_keys_of_the_test_count() {
    let [first, second, unknown] = [1, 2, 3].map(|id| TestIdValueObject::from_numbers(0, id));
    let recorded = [facts(&first, "thxir"), facts(&second, "their")].concat();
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
