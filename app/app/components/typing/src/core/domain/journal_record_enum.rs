//! The facts the journal holds.

use super::key_event_value_object::KeyEventValueObject;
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
    TestFinished {
        test: TestIdValueObject,
        ending: TestEndingValueObject,
    },
}

#[cfg(test)]
#[path = "journal_record_enum_test.rs"]
mod journal_record_enum_test;
