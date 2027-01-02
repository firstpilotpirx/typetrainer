use super::{
    JournalRecordEnum, KeyBatchValueObject, TestHistoryAggregateRoot, TestIdValueObject,
    TestStartValueObject, TypingTestEntity,
};
use crate::core::domain::lesson::lesson_state_enum::LessonStateEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{
    MINUTE, WHOLE, facts_of, ladder_line, length, practice, press, presses, spot, start,
    start_by_steps,
};
use crate::{LadderStepEnum, LayoutEnum};

fn id(low: u64) -> TestIdValueObject {
    TestIdValueObject::from_numbers(0, low)
}

fn words(word: &str) -> TestWordsValueObject {
    TestWordsValueObject::new(vec![word.to_owned()])
}

fn batch<const N: usize>(numbers: [u32; N]) -> KeyBatchValueObject {
    KeyBatchValueObject::from_keys(numbers.map(press).to_vec()).unwrap()
}

/// Records the keys as the use case does; says how many facts that took.
fn type_keys<const N: usize>(history: &mut TestHistoryAggregateRoot, numbers: [u32; N]) -> usize {
    let records = history
        .typed(&id(1), Some(start("their")), batch(numbers))
        .unwrap();
    let count = records.len();
    for record in records {
        history.apply(record);
    }
    count
}

#[test]
fn repeated_keys_give_no_new_facts() {
    let mut history = TestHistoryAggregateRoot::default();

    assert_eq!(type_keys(&mut history, [0, 1]), 3);
    assert_eq!(type_keys(&mut history, [0, 1]), 0);
    assert_eq!(type_keys(&mut history, [1, 2]), 1);
}

#[test]
fn the_first_keys_need_the_start_of_the_test() {
    let history = TestHistoryAggregateRoot::default();

    assert_eq!(history.typed(&id(1), None, batch([0])), None);
    assert_eq!(history.typed(&id(1), None, batch([])), Some(Vec::new()));
}

#[test]
fn the_words_the_trainer_gave_count() {
    let mut history = TestHistoryAggregateRoot::default();
    history.offer(TypingTestEntity::new(
        id(1),
        length(120),
        words("given"),
        None,
    ));

    let records = history
        .typed(&id(1), Some(start("their")), batch([0]))
        .unwrap();

    let own = TestStartValueObject {
        length: length(120),
        ..start("given")
    };
    let expected = JournalRecordEnum::TestStarted {
        test: id(1),
        start: own,
    };
    assert_eq!(records[0], expected);
}

#[test]
fn only_the_last_hundred_untyped_tests_are_remembered() {
    let mut history = TestHistoryAggregateRoot::default();
    for low in 0..=100 {
        history.offer(TypingTestEntity::new(
            id(low),
            length(60),
            words("given"),
            None,
        ));
    }
    let recorded_words = |low| {
        let records = history.typed(&id(low), Some(start("their")), batch([0]));
        let JournalRecordEnum::TestStarted { start, .. } = records.unwrap().remove(0) else {
            panic!("no start");
        };
        start.words
    };

    assert_eq!(recorded_words(0), words("their"));
    assert_eq!(recorded_words(1), words("given"));
}

#[test]
fn the_words_of_a_typed_test_are_recent() {
    let mut history = TestHistoryAggregateRoot::default();
    assert!(!history.recent().contains("their"));

    type_keys(&mut history, [0]);

    assert!(history.recent().contains("their"));
}

#[test]
fn practice_leaves_tests_alone() {
    let mut history = TestHistoryAggregateRoot::default();
    let practised = TestStartValueObject {
        practice: Some(practice(PracticeKindEnum::Words, "all", &[])),
        ..start("their")
    };

    let records = history.typed(&id(1), Some(practised), batch([0])).unwrap();
    for record in records {
        history.apply(record);
    }

    assert!(!history.recent().contains("their"));
    assert_eq!(history.typed(&id(1), None, batch([1])).unwrap().len(), 1);
}

#[test]
fn the_practice_the_trainer_gave_counts() {
    let mut history = TestHistoryAggregateRoot::default();
    let given = practice(PracticeKindEnum::Letters, "all", &["r", "b"]);
    history.offer(TypingTestEntity::new(
        id(1),
        length(120),
        words("given"),
        Some(given.clone()),
    ));

    let records = history.typed(&id(1), Some(start("their")), batch([0]));

    let JournalRecordEnum::TestStarted { start, .. } = records.unwrap().remove(0) else {
        panic!("no start");
    };
    assert_eq!(start.practice, Some(given));
}

#[test]
fn a_finished_test_has_a_result_and_takes_no_more_keys() {
    let mut history = TestHistoryAggregateRoot::default();
    type_keys(&mut history, [0]);
    assert_eq!(history.result(&id(1)), None);

    history.apply(history.ended(&id(1), WHOLE).unwrap());

    let result = history.result(&id(1)).cloned();
    assert!(result.is_some());
    assert_eq!(history.ended(&id(1), WHOLE), None);
    assert_eq!(type_keys(&mut history, [1]), 0);
    history.apply(JournalRecordEnum::TestStarted {
        test: id(1),
        start: start("again"),
    });
    assert_eq!(history.result(&id(1)).cloned(), result);
    assert!(!history.recent().contains("again"));
}

#[test]
fn facts_about_an_unknown_test_change_nothing() {
    let mut history = TestHistoryAggregateRoot::default();

    history.apply(JournalRecordEnum::TestFinished {
        test: id(1),
        ending: WHOLE,
    });

    assert_eq!(history.result(&id(1)), None);
    assert_eq!(history.ended(&id(1), WHOLE), None);
}

#[test]
fn an_unfinished_test_changes_no_weak_spot() {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let mut history = TestHistoryAggregateRoot::new(&list);
    let before = history.spots().report();
    history.apply(JournalRecordEnum::TestStarted {
        test: id(1),
        start: start("their"),
    });
    for key in presses("their", "x⌫x⌫their", 10) {
        history.apply(JournalRecordEnum::Key { test: id(1), key });
    }

    assert_eq!(history.spots().report(), before);

    history.apply(history.ended(&id(1), WHOLE).unwrap());
    assert_eq!(history.spots().report().mixed_up.len(), 1);
}

/// A history in which practice by steps was given and its first key typed.
fn with_steps() -> TestHistoryAggregateRoot {
    let mut history = TestHistoryAggregateRoot::default();
    let steps = start_by_steps(&["tttt"]).steps.unwrap();
    history.offer(TypingTestEntity::by_steps(id(1), length(MINUTE), steps));
    type_keys(&mut history, [0]);
    history
}

#[test]
fn practice_by_steps_keeps_the_lines_the_trainer_gave_and_grows() {
    let mut history = with_steps();
    let b = spot(PracticeKindEnum::Letters, "b");

    history.apply(JournalRecordEnum::LineAdded {
        test: id(1),
        line: ladder_line(&b, LadderStepEnum::Keys, "bbbb"),
    });

    let grown = start_by_steps(&["tttt", "bbbb"]);
    let begun = history.unfinished(&id(1)).unwrap().start();
    assert_eq!((&begun.words, &begun.steps), (&grown.words, &grown.steps));
    assert!(history.unfinished(&id(2)).is_none());
}

#[test]
fn the_words_of_practice_by_steps_are_not_recent() {
    assert!(!with_steps().recent().contains("tttt"));
}

#[test]
fn finished_practice_by_steps_tells_how_far_its_mistakes_came() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let practice = start_by_steps(&["bb"]);
    let keys = presses("bb ", "bb ", 1);
    let mut facts = facts_of(1, &practice, keys, WHOLE);
    let end = facts.pop().unwrap();
    let mut history = TestHistoryAggregateRoot::default();
    let state =
        |history: &TestHistoryAggregateRoot| history.lessons().state_of(&b, LayoutEnum::Qwerty);

    for fact in facts {
        history.apply(fact);
    }
    assert_eq!(state(&history), LessonStateEnum::New);
    history.apply(end);

    let second = LessonStateEnum::Begun(LadderStepEnum::Combinations);
    assert_eq!(state(&history), second);
}
