use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::{AddLineError, AddLineUseCase, TestHistoryAggregateRoot, TestIdValueObject};
use crate::lib_test::{Outside, WHOLE, catalogue, facts_of, presses, start, start_by_steps};
use crate::{LadderStepEnum, TestStartValueObject};

const LINE: &str = "bnbn nbnb bnbn nbnb";
const HELD: usize = 3;

fn test_id() -> TestIdValueObject {
    TestIdValueObject::from_numbers(0, 1)
}

/// The use case for a begun test of which this text is typed.
fn begun(start: &TestStartValueObject, typed: &str, outside: &Arc<Outside>) -> AddLineUseCase {
    let mut facts = facts_of(1, start, presses(typed, typed, 1), WHOLE);
    facts.pop();
    let mut history = TestHistoryAggregateRoot::default();
    for fact in facts {
        history.apply(fact);
    }
    let catalogue = Arc::new(catalogue(&["best", "job", "about"]));
    let history = Arc::new(Mutex::new(history));
    AddLineUseCase::new(catalogue, history, outside.clone(), outside.clone())
}

fn practice(typed: &str, outside: &Arc<Outside>) -> AddLineUseCase {
    begun(&start_by_steps(&[LINE; HELD]), typed, outside)
}

#[test]
fn a_well_typed_line_is_followed_by_the_next_step() {
    let outside: Arc<Outside> = Arc::default();
    let add = practice(&format!("{LINE} b"), &outside);

    let added = add.execute(&test_id(), HELD).unwrap();

    assert_eq!(added.line.step, LadderStepEnum::Combinations);
    assert_eq!(added.last_right, Some(100_000));
    assert_eq!(outside.records.load(Ordering::Relaxed), 1);
}

#[test]
fn the_same_question_gives_the_same_line() {
    let outside: Arc<Outside> = Arc::default();
    let add = practice("b", &outside);

    let first = add.execute(&test_id(), HELD).unwrap();
    let again = add.execute(&test_id(), HELD).unwrap();
    let start = add.execute(&test_id(), 0).unwrap();

    assert_eq!((&again, first.last_right), (&first, None));
    assert_eq!(start.line.words.join(" "), LINE);
    assert_eq!(outside.calls.load(Ordering::Relaxed), 1);
}

#[test]
fn a_line_that_could_not_be_written_can_be_asked_for_again() {
    let outside: Arc<Outside> = Arc::default();
    let add = practice("b", &outside);

    outside.full.store(true, Ordering::Relaxed);
    let refused = add.execute(&test_id(), HELD);
    outside.full.store(false, Ordering::Relaxed);
    let next = add.execute(&test_id(), HELD + 1);
    let taken = add.execute(&test_id(), HELD);

    assert!(matches!(refused, Err(AddLineError::Journal(_))));
    assert_eq!(next, Err(AddLineError::TooMany { lines: HELD }));
    assert!(taken.is_ok());
}

#[test]
fn only_practice_by_steps_that_is_typed_grows() {
    let outside: Arc<Outside> = Arc::default();
    let add = begun(&start("their"), "their", &outside);
    let unknown = TestIdValueObject::from_numbers(0, 2);

    assert_eq!(add.execute(&test_id(), 1), Err(AddLineError::NoSteps));
    assert_eq!(add.execute(&unknown, 1), Err(AddLineError::UnknownTest));
    assert_eq!(outside.calls.load(Ordering::Relaxed), 0);
}
