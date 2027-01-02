use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::{AddLineError, AddLineUseCase, TestHistoryAggregateRoot, TestIdValueObject};
use crate::lib_test::{Outside, WHOLE, catalogue, facts_of, presses, start, start_by_steps};
use crate::{LadderStepEnum, LayoutEnum, LessonMarkValueObject, TestStartValueObject};

const LINE: &str = "bnbn nbnb bnbn nbnb";
const HELD: usize = 3;

fn test_id() -> TestIdValueObject {
    TestIdValueObject::from_numbers(0, 1)
}

/// The use case for a begun test of which this text is typed.
fn begun(start: &TestStartValueObject, typed: &str, outside: &Arc<Outside>) -> AddLineUseCase {
    begun_with(&["best", "job", "about"], start, typed, outside)
}

fn begun_with(
    list: &[&str],
    start: &TestStartValueObject,
    typed: &str,
    outside: &Arc<Outside>,
) -> AddLineUseCase {
    let mut facts = facts_of(1, start, presses(typed, typed, 1), WHOLE);
    facts.pop();
    let mut history = TestHistoryAggregateRoot::default();
    for fact in facts {
        history.apply(fact);
    }
    let catalogue = Arc::new(catalogue(list));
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

/// Practice of "b" whose one typed line was of the last step.
fn at_the_end(lesson: Option<LessonMarkValueObject>) -> TestStartValueObject {
    let mut start = start_by_steps(&[LINE; HELD]);
    let steps = start.steps.as_mut().unwrap();
    for line in &mut steps.lines {
        line.step = LadderStepEnum::Mixed;
    }
    steps.lesson = lesson;
    start
}

#[test]
fn a_lesson_ends_when_its_last_step_is_passed() {
    let outside: Arc<Outside> = Arc::default();
    let typed = format!("{LINE} ");
    let mark = LessonMarkValueObject {
        capitals: false,
        mix: None,
    };
    let lesson = begun(&at_the_end(Some(mark)), &typed, &outside);

    let over = lesson.execute(&test_id(), HELD).unwrap();
    let again = lesson.execute(&test_id(), HELD - 1).unwrap();

    assert!(over.done && again.done);
    assert_eq!(over.line.words.join(" "), LINE);
    assert_eq!(over.last_right, Some(100_000));
    assert_eq!(outside.calls.load(Ordering::Relaxed), 0);
    let too_many = lesson.execute(&test_id(), HELD + 1);
    assert_eq!(too_many, Err(AddLineError::TooMany { lines: HELD }));

    let practice = begun(&at_the_end(None), &typed, &outside);
    assert!(!practice.execute(&test_id(), HELD).unwrap().done);
}

#[test]
fn an_added_line_of_a_mix_keeps_the_words_of_its_layout() {
    let words_in = |layout| {
        let mark = LessonMarkValueObject {
            capitals: false,
            mix: Some("bottom-row".to_owned()),
        };
        let mut start = at_the_end(Some(mark));
        start.steps.as_mut().unwrap().layout = Some(layout);
        let list = ["bob", "bmw"];
        let add = begun_with(&list, &start, "b", &Arc::default());
        let added = add.execute(&test_id(), HELD).unwrap();
        added.line.words.concat()
    };

    assert!(words_in(LayoutEnum::Qwerty).contains('o'));
    assert!(!words_in(LayoutEnum::Dvorak).contains('o'));
}
