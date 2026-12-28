//! Records what the user types.

use std::sync::{Arc, Mutex, PoisonError};

use super::journal_repository::JournalRepository;
use super::record_keys_error::RecordKeysError;
use crate::core::domain::key_batch_value_object::KeyBatchValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_start_value_object::TestStartValueObject;

/// Writes every key once, however often it is sent.
#[derive(Debug)]
pub(crate) struct RecordKeysUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    journal: Arc<dyn JournalRepository>,
}

impl RecordKeysUseCase {
    pub(crate) fn new(
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: Arc<dyn JournalRepository>,
    ) -> Self {
        Self { history, journal }
    }

    /// Records the keys that are new; after a failure the same keys can be sent again.
    pub(crate) fn execute(
        &self,
        test: &TestIdValueObject,
        start: Option<TestStartValueObject>,
        keys: KeyBatchValueObject,
    ) -> Result<(), RecordKeysError> {
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let records = history
            .typed(test, start, keys)
            .ok_or(RecordKeysError::NoStart)?;
        if records.is_empty() {
            return Ok(());
        }
        self.journal.append(&records)?;
        for record in records {
            history.apply(record);
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "record_keys_use_case_test.rs"]
mod record_keys_use_case_test;
