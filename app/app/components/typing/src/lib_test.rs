//! What the unit tests share: made-up facts about a test and a computer without a disk.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use crate::core::application::journal_error::JournalError;
use crate::core::application::journal_repository::JournalRepository;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::typing_use_cases::TypingUseCases;
use crate::{
    JournalRecordEnum, KeyEventValueObject, KeyKindEnum, KeyPlaceValueObject,
    PracticeChoiceValueObject, PracticeKindEnum, StartTimeValueObject, TestEndEnum,
    TestEndingValueObject, TestLengthValueObject, TestStartValueObject, TestWordsValueObject,
    TypedKeyValueObject, WordListValueObject,
};

/// The end of a test of 60 seconds.
pub(crate) const WHOLE: TestEndingValueObject = TestEndingValueObject {
    ended: TestEndEnum::Time,
    elapsed_ms: 60_000,
};

/// A right press of `t` at the place of that number.
pub(crate) fn press(seq: u32) -> KeyEventValueObject {
    KeyEventValueObject {
        seq,
        kind: KeyKindEnum::Press,
        at_ms: 0,
        expected: 't',
        typed: typed("t"),
        place: KeyPlaceValueObject {
            word: 0,
            position: seq,
        },
        correction: false,
    }
}

pub(crate) fn typed(text: &str) -> TypedKeyValueObject {
    TypedKeyValueObject::from_text(text).unwrap()
}

/// The seconds of the usual test.
pub(crate) const MINUTE: u16 = 60;

/// The length of that many seconds.
pub(crate) fn length(seconds: u16) -> TestLengthValueObject {
    TestLengthValueObject::from_seconds(seconds).unwrap()
}

/// The begin of a test of 60 seconds with one word.
pub(crate) fn start(word: &str) -> TestStartValueObject {
    TestStartValueObject {
        length: length(MINUTE),
        started_at: StartTimeValueObject::from_text("2026-01-31T08:30:00Z").unwrap(),
        words: TestWordsValueObject::new(vec![word.to_owned()]),
        practice: None,
    }
}

/// The practice of a group without capital letters.
pub(crate) fn practice(
    kind: PracticeKindEnum,
    group: &str,
    chosen: &[&str],
) -> PracticeChoiceValueObject {
    let chosen = chosen.iter().map(|&item| item.to_owned()).collect();
    PracticeChoiceValueObject::new(kind, group.to_owned(), chosen, false).unwrap()
}

/// Counts the calls and the facts of the journal, takes none while it is full, and always draws
/// the same number.
#[derive(Debug, Default)]
pub(crate) struct Outside {
    pub(crate) calls: AtomicUsize,
    pub(crate) records: AtomicUsize,
    pub(crate) full: AtomicBool,
}

impl JournalRepository for Outside {
    fn replay(&self, _show: &mut dyn FnMut(JournalRecordEnum)) -> Result<(), JournalError> {
        Ok(())
    }

    fn append(&self, records: &[JournalRecordEnum]) -> Result<(), JournalError> {
        self.calls.fetch_add(1, Ordering::Relaxed);
        if self.full.load(Ordering::Relaxed) {
            return Err(JournalError {
                folder: "journal".to_owned(),
                reason: "full".to_owned(),
            });
        }
        self.records.fetch_add(records.len(), Ordering::Relaxed);
        Ok(())
    }
}

impl RandomService for Outside {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(1)
    }
}

/// The use cases with a list of one word.
pub(crate) fn use_cases() -> Arc<TypingUseCases> {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    let outside = Arc::new(Outside::default());
    Arc::new(TypingUseCases::new(
        list,
        <_>::default(),
        outside.clone(),
        outside,
    ))
}
