use std::sync::{Arc, Mutex};

use super::{
    JournalRecordEnum, ShowTestWeakSpotsUseCase, TestHistoryAggregateRoot, TestIdValueObject,
};
use crate::lib_test::{
    Recorded, WHOLE, facts_of, ladder_line, presses, spot, spot_names, start_by_steps,
    start_of_text,
};
use crate::{LadderStepEnum, PracticeKindEnum};

const DAY: &str = "2026-01-31";

fn show_of(recorded: Vec<JournalRecordEnum>) -> ShowTestWeakSpotsUseCase {
    let mut history = TestHistoryAggregateRoot::default();
    recorded
        .iter()
        .cloned()
        .for_each(|fact| history.apply(fact));
    let journal = Arc::new(Recorded(recorded));
    ShowTestWeakSpotsUseCase::new(Arc::new(Mutex::new(history)), journal)
}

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
    let show = show_of(recorded);
    let letters = |test| show.execute(test).unwrap().map(|report| report.letters);

    assert_eq!(spot_names(&letters(&first).unwrap()), ["e"]);
    assert_eq!(letters(&second).unwrap().spots(), []);
    assert_eq!(letters(&unknown), None);
}

#[test]
fn the_added_lines_count_too() {
    let test = TestIdValueObject::from_numbers(0, 1);
    let keys = presses("bn their", "bn thxir", 1);
    let b = spot(PracticeKindEnum::Letters, "b");
    let added = JournalRecordEnum::LineAdded {
        test: test.clone(),
        line: ladder_line(&b, LadderStepEnum::Words, "their"),
    };
    let mut facts = facts_of(1, &start_by_steps(&["bn"]), keys, WHOLE);
    facts.insert(1, added);

    let report = show_of(facts).execute(&test).unwrap().unwrap();

    assert_eq!(spot_names(&report.letters), ["e"]);
}
