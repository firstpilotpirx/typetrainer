use super::{
    JournalLineRecord, JournalLineToDomainMapper, JournalRecordEnum, KeyEventValueObject,
    KeyKindEnum, KeyKindRecord, KeyPlaceValueObject, StartTimeValueObject, TestEndingValueObject,
    TestIdValueObject, TestStartValueObject, VersionRecord,
};
use crate::adapters::secondary::journal::filesystem::journal_line_record::ModeRecord;
use crate::lib_test::{length, practice, start, start_by_steps, typed};
use crate::{PracticeKindEnum, TestEndEnum};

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
    let begun = |practice| JournalRecordEnum::TestStarted {
        test: test(),
        start: TestStartValueObject {
            length: length(120),
            started_at: StartTimeValueObject::from_text("2026-01-31T09:30:00+01:00").unwrap(),
            practice,
            ..start("their")
        },
    };
    let trained = practice(PracticeKindEnum::Letters, "all", &["t"]);
    let mut facts = vec![begun(None), begun(Some(trained))];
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

    let by_steps = start_by_steps(&["bnbn nbnb", "bbnn"]);
    let line = by_steps.steps.as_ref().unwrap().lines[1].clone();
    facts.extend([
        JournalRecordEnum::TestStarted {
            test: test(),
            start: by_steps,
        },
        JournalRecordEnum::LineAdded { test: test(), line },
    ]);

    for fact in facts {
        let line = JournalLineToDomainMapper::to_line(&fact);

        assert_eq!(JournalLineToDomainMapper::to_domain(line), Some(fact));
    }
}

#[test]
fn a_line_is_a_fact_only_with_a_length_a_test_can_have() {
    let read = |seconds| {
        JournalLineToDomainMapper::to_domain(JournalLineRecord::TestStarted {
            v: VersionRecord,
            test: "0".repeat(32),
            mode: ModeRecord::Normal,
            practice: None,
            steps: None,
            seconds,
            started_at: "2026-01-31T09:30:00+01:00".to_owned(),
            words: vec!["their".to_owned()],
        })
        .is_some()
    };

    assert_eq!([60, 120, 90].map(read), [true, true, true]);
    assert_eq!([9, 301].map(read), [false, false]);
}

const MINUTE: u16 = 60;
const ID_DIGITS: usize = 32;

/// Whether the start of a test of that mode and length is a fact.
fn is_start(mode: &str, seconds: u16) -> bool {
    let line = format!(
        r#"{{"type":"test_started","v":1,"test":"{}",{mode},"seconds":{seconds},"started_at":"2026-01-31T09:30:00+01:00","words":["their"]}}"#,
        "0".repeat(ID_DIGITS)
    );
    JournalLineToDomainMapper::to_domain(serde_json::from_str(&line).unwrap()).is_some()
}

#[test]
fn a_line_whose_mode_does_not_fit_its_practice_is_no_fact() {
    let read = |mode: &str| is_start(mode, MINUTE);
    let practice = r#""practice":{"what":"words","group":"all","chosen":[],"capitals":false}"#;
    let steps = r#""steps":{"spots":[{"what":"letters","name":"b"}],"lines":[]}"#;

    assert!(read(r#""mode":"normal""#));
    assert!(read(&format!(r#""mode":"practice",{practice}"#)));
    assert!(!read(r#""mode":"practice""#));
    assert!(!read(&format!(r#""mode":"normal",{practice}"#)));
    assert!(read(&format!(r#""mode":"practice",{steps}"#)));
    assert!(!read(&format!(r#""mode":"normal",{steps}"#)));
    assert!(!read(&format!(r#""mode":"practice",{practice},{steps}"#)));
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

#[test]
fn only_a_line_with_the_mark_of_a_lesson_lasts_an_hour() {
    let read = |seconds: u16, lesson: &str| {
        let mode = format!(r#""mode":"practice","steps":{{"spots":[],"lines":[]{lesson}}}"#);
        is_start(&mode, seconds)
    };
    let mark = r#","lesson":{"capitals":false}"#;

    assert!(read(3_600, mark) && read(300, mark));
    assert!(!read(3_600, "") && !read(3_599, mark));
}
