use super::{
    JournalLineRecord, JournalLineToDomainMapper, JournalRecordEnum, KeyEventValueObject,
    KeyKindEnum, KeyKindRecord, KeyPlaceValueObject, StartTimeValueObject, TestEndEnum,
    TestEndingValueObject, TestIdValueObject, TestLengthEnum, TestStartValueObject, VersionRecord,
};
use crate::lib_test::{start, typed};

const SEQ: u32 = 7;
const AT_MS: u32 = 1_234;
const PLACE: KeyPlaceValueObject = KeyPlaceValueObject {
    word: 2,
    position: 5,
};

fn key(kind: KeyKindEnum) -> KeyEventValueObject {
    KeyEventValueObject {
        seq: SEQ,
        kind,
        at_ms: AT_MS,
        expected: ' ',
        typed: typed("Backspace"),
        place: PLACE,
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
            ..start("their")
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
