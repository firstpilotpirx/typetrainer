//! Turns facts into lines and back.

use super::journal_line_record::{JournalLineRecord, KeyKindRecord, ModeRecord, VersionRecord};
use super::ladder_record::{LadderLineRecord, LadderStartRecord};
use super::practice_record::PracticeRecord;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::key_event_value_object::KeyEventValueObject;
use crate::core::domain::key_kind_enum::KeyKindEnum;
use crate::core::domain::key_place_value_object::KeyPlaceValueObject;
use crate::core::domain::ladder::ladder_line_value_object::LadderLineValueObject;
use crate::core::domain::ladder::ladder_start_value_object::LadderStartValueObject;
use crate::core::domain::practice::practice_choice_value_object::PracticeChoiceValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_length_value_object::TestLengthValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::core::domain::typed_key_value_object::TypedKeyValueObject;

/// Maps between the lines of the file and the facts of the domain.
#[derive(Debug)]
pub(crate) struct JournalLineToDomainMapper;

impl JournalLineToDomainMapper {
    /// The line of a fact.
    pub(crate) fn to_line(record: &JournalRecordEnum) -> JournalLineRecord {
        match record {
            JournalRecordEnum::TestStarted { test, start } => start_line(test, start),
            JournalRecordEnum::Key { test, key } => key_line(test, key),
            JournalRecordEnum::LineAdded { test, line } => added_line(test, line),
            JournalRecordEnum::TestFinished { test, ending } => JournalLineRecord::TestFinished {
                v: VersionRecord,
                test: test.as_str().to_owned(),
                ended: ending.ended.into(),
                elapsed_ms: ending.elapsed_ms,
            },
        }
    }

    /// The fact of a line; `None` when a value cannot belong to a test.
    pub(crate) fn to_domain(line: JournalLineRecord) -> Option<JournalRecordEnum> {
        match line {
            line @ JournalLineRecord::TestStarted { .. } => start_fact(line),
            line @ JournalLineRecord::Key { .. } => key_fact(line),
            line @ JournalLineRecord::LineAdded { .. } => added_fact(line),
            JournalLineRecord::TestFinished {
                test,
                ended,
                elapsed_ms,
                ..
            } => Some(JournalRecordEnum::TestFinished {
                test: TestIdValueObject::from_text(&test)?,
                ending: TestEndingValueObject {
                    ended: ended.into(),
                    elapsed_ms,
                },
            }),
        }
    }
}

fn start_fact(line: JournalLineRecord) -> Option<JournalRecordEnum> {
    let JournalLineRecord::TestStarted {
        test,
        mode,
        practice,
        steps,
        seconds,
        started_at,
        words,
        ..
    } = line
    else {
        return None;
    };
    if !fits(
        mode,
        usize::from(practice.is_some()) + usize::from(steps.is_some()),
    ) {
        return None;
    }
    let practice = practice.map(PracticeChoiceValueObject::try_from);
    let steps = steps.map(LadderStartValueObject::from);
    let is_lesson = steps
        .as_ref()
        .is_some_and(LadderStartValueObject::is_lesson);
    Some(JournalRecordEnum::TestStarted {
        test: TestIdValueObject::from_text(&test)?,
        start: TestStartValueObject {
            length: TestLengthValueObject::of_start(seconds, is_lesson)?,
            started_at: StartTimeValueObject::from_text(&started_at)?,
            words: TestWordsValueObject::new(words),
            practice: practice.transpose().ok()?,
            steps,
        },
    })
}

/// Whether only practice names what is trained, and in one way.
fn fits(mode: ModeRecord, ways: usize) -> bool {
    match mode {
        ModeRecord::Normal => ways == 0,
        ModeRecord::Practice => ways == 1,
    }
}

fn mode_of(start: &TestStartValueObject) -> ModeRecord {
    if start.is_practice() {
        ModeRecord::Practice
    } else {
        ModeRecord::Normal
    }
}

fn start_line(test: &TestIdValueObject, start: &TestStartValueObject) -> JournalLineRecord {
    JournalLineRecord::TestStarted {
        v: VersionRecord,
        test: test.as_str().to_owned(),
        mode: mode_of(start),
        practice: start.practice.as_ref().map(PracticeRecord::from),
        steps: start.steps.as_ref().map(LadderStartRecord::from),
        seconds: start.length.seconds(),
        started_at: start.started_at.as_str().to_owned(),
        words: start.words.words().to_vec(),
    }
}

fn added_line(test: &TestIdValueObject, line: &LadderLineValueObject) -> JournalLineRecord {
    let LadderLineRecord {
        what,
        name,
        step,
        words,
    } = line.into();
    JournalLineRecord::LineAdded {
        v: VersionRecord,
        test: test.as_str().to_owned(),
        what,
        name,
        step,
        words,
    }
}

fn added_fact(line: JournalLineRecord) -> Option<JournalRecordEnum> {
    let JournalLineRecord::LineAdded {
        test,
        what,
        name,
        step,
        words,
        ..
    } = line
    else {
        return None;
    };
    let line = LadderLineRecord {
        what,
        name,
        step,
        words,
    };
    Some(JournalRecordEnum::LineAdded {
        test: TestIdValueObject::from_text(&test)?,
        line: line.into(),
    })
}

fn key_line(test: &TestIdValueObject, key: &KeyEventValueObject) -> JournalLineRecord {
    JournalLineRecord::Key {
        v: VersionRecord,
        test: test.as_str().to_owned(),
        seq: key.seq,
        kind: match key.kind {
            KeyKindEnum::Press => KeyKindRecord::Press,
            KeyKindEnum::Release => KeyKindRecord::Release,
        },
        at_ms: key.at_ms,
        expected: key.expected,
        typed: key.typed.as_str().to_owned(),
        word: key.place.word,
        position: key.place.position,
        correction: key.correction,
    }
}

fn key_fact(line: JournalLineRecord) -> Option<JournalRecordEnum> {
    let JournalLineRecord::Key {
        test,
        seq,
        kind,
        at_ms,
        expected,
        typed,
        word,
        position,
        correction,
        ..
    } = line
    else {
        return None;
    };
    Some(JournalRecordEnum::Key {
        test: TestIdValueObject::from_text(&test)?,
        key: KeyEventValueObject {
            seq,
            kind: match kind {
                KeyKindRecord::Press => KeyKindEnum::Press,
                KeyKindRecord::Release => KeyKindEnum::Release,
            },
            at_ms,
            expected,
            typed: TypedKeyValueObject::from_text(&typed)?,
            place: KeyPlaceValueObject { word, position },
            correction,
        },
    })
}

#[cfg(test)]
#[path = "journal_line_to_domain_mapper_test.rs"]
mod journal_line_to_domain_mapper_test;
