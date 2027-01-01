//! Lets the text of practice by steps grow.

use std::sync::{Arc, Mutex, PoisonError};

use super::add_line_error::AddLineError;
use super::journal_repository::JournalRepository;
use super::random_service::RandomService;
use crate::core::domain::journal_record_enum::JournalRecordEnum;
use crate::core::domain::ladder::added_line_value_object::AddedLineValueObject;
use crate::core::domain::ladder::ladder_text_domain_service::LadderTextDomainService;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;
use crate::core::domain::test_id_value_object::TestIdValueObject;

/// Writes every line once, however often it is asked for.
#[derive(Debug)]
pub(crate) struct AddLineUseCase {
    catalogue: Arc<PracticeCatalogueValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
    journal: Arc<dyn JournalRepository>,
    random: Arc<dyn RandomService>,
}

impl AddLineUseCase {
    pub(crate) fn new(
        catalogue: Arc<PracticeCatalogueValueObject>,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
        journal: Arc<dyn JournalRepository>,
        random: Arc<dyn RandomService>,
    ) -> Self {
        Self {
            catalogue,
            history,
            journal,
            random,
        }
    }

    /// The line after the first `have` ones; after a failure it can be asked for again.
    pub(crate) fn execute(
        &self,
        test: &TestIdValueObject,
        have: usize,
    ) -> Result<AddedLineValueObject, AddLineError> {
        let mut order = self.random.order()?;
        let mut history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let typed = history.unfinished(test).ok_or(AddLineError::UnknownTest)?;
        let steps = typed.start().steps.as_ref().ok_or(AddLineError::NoSteps)?;
        let course = typed.course().ok_or(AddLineError::NoSteps)?;
        let last_right = course.last_right();
        if let Some(line) = steps.lines.get(have) {
            let line = line.clone();
            return Ok(AddedLineValueObject { line, last_right });
        }
        let lines = steps.lines.len();
        if have > lines {
            return Err(AddLineError::TooMany { lines });
        }
        let lesson = steps.lesson.as_ref();
        let text = LadderTextDomainService::new(&self.catalogue, history.spots(), lesson);
        let line = text
            .next(&course, &mut order)
            .ok_or(AddLineError::NoSteps)?;
        let record = JournalRecordEnum::LineAdded {
            test: test.clone(),
            line: line.clone(),
        };
        self.journal.append(std::slice::from_ref(&record))?;
        history.apply(record);
        Ok(AddedLineValueObject { line, last_right })
    }
}

#[cfg(test)]
#[path = "add_line_use_case_test.rs"]
mod add_line_use_case_test;
