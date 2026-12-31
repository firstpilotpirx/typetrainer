//! The facts the journal holds.

use super::key_event_value_object::KeyEventValueObject;
use super::ladder::ladder_line_value_object::LadderLineValueObject;
use super::test_ending_value_object::TestEndingValueObject;
use super::test_id_value_object::TestIdValueObject;
use super::test_start_value_object::TestStartValueObject;

/// One fact about a test; the journal is a row of them, the oldest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JournalRecordEnum {
    TestStarted {
        test: TestIdValueObject,
        start: TestStartValueObject,
    },
    Key {
        test: TestIdValueObject,
        key: KeyEventValueObject,
    },
    /// The text of practice by steps grew.
    LineAdded {
        test: TestIdValueObject,
        line: LadderLineValueObject,
    },
    TestFinished {
        test: TestIdValueObject,
        ending: TestEndingValueObject,
    },
}

impl JournalRecordEnum {
    /// The test the fact is about.
    pub(crate) fn test(&self) -> &TestIdValueObject {
        match self {
            Self::TestStarted { test, .. }
            | Self::Key { test, .. }
            | Self::LineAdded { test, .. }
            | Self::TestFinished { test, .. } => test,
        }
    }
}

#[cfg(test)]
#[path = "journal_record_enum_test.rs"]
mod journal_record_enum_test;
