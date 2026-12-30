//! Gives the report about the weak spots of one test.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use super::journal_error::JournalError;
use super::journal_repository::JournalRepository;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::unfinished_test_entity::UnfinishedTestEntity;
use crate::core::domain::weakspot::weak_spot_report_value_object::WeakSpotReportValueObject;

/// Reports the weak spots of one finished test from its keys in the journal.
#[derive(Debug)]
pub(crate) struct ShowTestWeakSpotsUseCase {
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    journal: Arc<dyn JournalRepository>,
}

impl ShowTestWeakSpotsUseCase {
    pub(crate) fn new(
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: Arc<dyn JournalRepository>,
    ) -> Self {
        Self { history, journal }
    }

    /// The report; an unknown or unfinished test has none.
    pub(crate) fn execute(
        &self,
        test: &TestIdValueObject,
    ) -> Result<Option<WeakSpotReportValueObject>, JournalError> {
        if self.history().result(test).is_none() {
            return Ok(None);
        }
        // WHY: the history stays free for other calls while the journal is read.
        let typed = self.typed(test)?;
        let report = |typed: UnfinishedTestEntity| {
            let history = self.history();
            history.spots().report_of(typed.start(), typed.keys())
        };
        Ok(typed.map(report))
    }

    fn history(&self) -> MutexGuard<'_, TestHistoryAggregateRoot> {
        self.history.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The start and the keys of the test as they were recorded.
    fn typed(
        &self,
        wanted: &TestIdValueObject,
    ) -> Result<Option<UnfinishedTestEntity>, JournalError> {
        let mut typed: Option<UnfinishedTestEntity> = None;
        self.journal.replay(&mut |record| match record {
            JournalRecordEnum::TestStarted { test, start } if test == *wanted => {
                typed.get_or_insert_with(|| UnfinishedTestEntity::new(start));
            }
            JournalRecordEnum::Key { test, key } if test == *wanted => {
                if let Some(typed) = &mut typed {
                    typed.add(key);
                }
            }
            JournalRecordEnum::TestStarted { .. }
            | JournalRecordEnum::Key { .. }
            | JournalRecordEnum::TestFinished { .. } => {}
        })?;
        Ok(typed)
    }
}

#[cfg(test)]
#[path = "show_test_weak_spots_use_case_test.rs"]
mod show_test_weak_spots_use_case_test;
