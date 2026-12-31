//! A test that was typed and has no end yet.

use super::journal_record_enum::JournalRecordEnum;
use super::key_event_value_object::KeyEventValueObject;
use super::ladder::ladder_course_value_object::LadderCourseValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_start_value_object::TestStartValueObject;
use super::typing_result_domain_service::TypingResultDomainService;
use super::typing_result_value_object::TypingResultValueObject;

/// The start of a test and its keys so far.
#[derive(Debug)]
pub(crate) struct UnfinishedTestEntity {
    start: TestStartValueObject,
    keys: Vec<KeyEventValueObject>,
}

impl UnfinishedTestEntity {
    pub(crate) fn new(start: TestStartValueObject) -> Self {
        Self {
            start,
            keys: Vec::new(),
        }
    }

    /// The number of the last key.
    pub(crate) fn last_seq(&self) -> Option<u32> {
        self.keys.last().map(|key| key.seq)
    }

    /// Adds a key that follows the last one; a key it already has changes nothing.
    pub(crate) fn add(&mut self, key: KeyEventValueObject) {
        if self.last_seq().is_none_or(|last| key.seq > last) {
            self.keys.push(key);
        }
    }

    /// Takes in a fact that was recorded between the start and the end of this test.
    pub(crate) fn take(&mut self, record: JournalRecordEnum) {
        match record {
            JournalRecordEnum::Key { key, .. } => self.add(key),
            JournalRecordEnum::LineAdded { line, .. } => self.start.add_line(line),
            JournalRecordEnum::TestStarted { .. } | JournalRecordEnum::TestFinished { .. } => {}
        }
    }

    pub(crate) fn start(&self) -> &TestStartValueObject {
        &self.start
    }

    pub(crate) fn keys(&self) -> &[KeyEventValueObject] {
        &self.keys
    }

    pub(crate) fn result(&self, ending: TestEndingValueObject) -> TypingResultValueObject {
        TypingResultValueObject {
            trained: self.course().as_ref().map(LadderCourseValueObject::trained),
            ..TypingResultDomainService::count(self.start.length, ending, &self.keys)
        }
    }

    /// How far the mistakes of practice by steps are; nothing for any other test.
    pub(crate) fn course(&self) -> Option<LadderCourseValueObject> {
        let steps = self.start.steps.as_ref()?;
        let length = self.start.length;
        Some(LadderCourseValueObject::after(steps, &self.keys, length))
    }
}

#[cfg(test)]
#[path = "unfinished_test_entity_test.rs"]
mod unfinished_test_entity_test;
