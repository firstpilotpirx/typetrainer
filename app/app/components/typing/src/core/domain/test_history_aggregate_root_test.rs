use super::TestHistoryAggregateRoot;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_enum::TestLengthEnum;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;
use crate::core::domain::typing_test_entity::TypingTestEntity;

const ENDING: TestEndingValueObject = TestEndingValueObject {
    ended: TestEndEnum::Time,
    elapsed_ms: 60_000,
};

fn id(low: u64) -> TestIdValueObject {
    TestIdValueObject::from_numbers(0, low)
}

fn words(word: &str) -> TestWordsValueObject {
    TestWordsValueObject::new(vec![word.to_owned()])
}

fn start(word: &str) -> TestStartValueObject {
    TestStartValueObject {
        length: TestLengthEnum::Short,
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: words(word),
    }
}

fn batch<const N: usize>(numbers: [u32; N]) -> KeyBatchValueObject {
    let keys = numbers.map(|seq| KeyEventValueObject {
        seq,
        kind: KeyKindEnum::Press,
        at_ms: 0,
        expected: 't',
        typed: TypedKeyValueObject::from_text("t").unwrap(),
        place: KeyPlaceValueObject {
            word: 0,
            position: seq,
        },
        correction: false,
    });
    KeyBatchValueObject::from_keys(keys.to_vec()).unwrap()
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
        TestLengthEnum::Long,
        words("given"),
    ));

    let records = history
        .typed(&id(1), Some(start("their")), batch([0]))
        .unwrap();

    let own = TestStartValueObject {
        length: TestLengthEnum::Long,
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
            TestLengthEnum::Short,
            words("given"),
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
fn a_finished_test_has_a_result_and_takes_no_more_keys() {
    let mut history = TestHistoryAggregateRoot::default();
    type_keys(&mut history, [0]);
    assert_eq!(history.result(&id(1)), None);

    history.apply(history.ended(&id(1), ENDING).unwrap());

    let result = history.result(&id(1)).cloned();
    assert!(result.is_some());
    assert_eq!(history.ended(&id(1), ENDING), None);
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
        ending: ENDING,
    });

    assert_eq!(history.result(&id(1)), None);
    assert_eq!(history.ended(&id(1), ENDING), None);
}
