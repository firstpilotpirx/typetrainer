use super::JournalLineToDomainMapper;
use crate::adapters::secondary::journal::filesystem::journal_line_record::{
    JournalLineRecord, KeyKindRecord, VersionRecord,
};
use crate::core::domain::journal_record_enum::JournalRecordEnum;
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

fn key(kind: KeyKindEnum) -> KeyEventValueObject {
    KeyEventValueObject {
        seq: 7,
        kind,
        at_ms: 1234,
        expected: ' ',
        typed: TypedKeyValueObject::from_text("Backspace").unwrap(),
        place: KeyPlaceValueObject {
            word: 2,
            position: 5,
        },
        correction: true,
    }
}

#[test]
fn every_fact_comes_back_from_its_line() {
    let test = || TestIdValueObject::from_numbers(1, 2);
    let mut facts = vec![JournalRecordEnum::TestStarted {
        test: test(),
        start: TestStartValueObject {
            length: TestLengthEnum::Long,
            started_at: StartTimeValueObject::from_text("2026-01-31T09:30:00+01:00").unwrap(),
            words: TestWordsValueObject::new(vec!["their".to_owned()]),
        },
    }];
    facts.extend(
        [KeyKindEnum::Press, KeyKindEnum::Release].map(|kind| JournalRecordEnum::Key {
            test: test(),
            key: key(kind),
        }),
    );
    facts.extend([TestEndEnum::Time, TestEndEnum::Stopped].map(|ended| {
        JournalRecordEnum::TestFinished {
            test: test(),
            ending: TestEndingValueObject {
                ended,
                elapsed_ms: 900,
            },
        }
    }));

    for fact in facts {
        let line = JournalLineToDomainMapper::to_line(&fact);

        assert_eq!(JournalLineToDomainMapper::to_domain(line), Some(fact));
    }
}

#[test]
fn a_line_with_a_value_no_test_has_is_no_fact() {
    let with = |test: &str, typed: &str| {
        JournalLineToDomainMapper::to_domain(JournalLineRecord::Key {
            v: VersionRecord,
            test: test.to_owned(),
            seq: 0,
            kind: KeyKindRecord::Press,
            at_ms: 0,
            expected: 't',
            typed: typed.to_owned(),
            word: 0,
            position: 0,
            correction: false,
        })
    };
    let id = "0".repeat(32);

    assert!(with(&id, "t").is_some());
    assert!(with(&id, "Enter").is_none());
    assert!(with("one", "t").is_none());
}
