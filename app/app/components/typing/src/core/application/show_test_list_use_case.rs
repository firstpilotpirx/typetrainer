//! Lists the tests of a period.

use std::sync::Arc;

use super::journal_error::JournalError;
use super::journal_repository::JournalRepository;
use super::today_service::TodayService;
use crate::core::domain::review::test_list_entity::TestListEntity;
use crate::core::domain::review::test_list_value_object::TestListValueObject;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;

/// Counts the journal anew for each question about a period that ends today.
#[derive(Debug)]
pub(crate) struct ShowTestListUseCase {
    journal: Arc<dyn JournalRepository>,
    today: Arc<dyn TodayService>,
}

impl ShowTestListUseCase {
    pub(crate) fn new(journal: Arc<dyn JournalRepository>, today: Arc<dyn TodayService>) -> Self {
        Self { journal, today }
    }

    /// The finished tests or practices with the numbers of correction of all of them; every row or
    /// only so many of the newest.
    pub(crate) fn execute(
        &self,
        period: PeriodEnum,
        of: StatisticsKindEnum,
        rows: Option<usize>,
    ) -> Result<TestListValueObject, JournalError> {
        let today = self.today.today();
        let mut listed = TestListEntity::new(StatisticsQuestionValueObject { period, of, today });
        self.journal.read(&mut |record| listed.apply(record))?;
        let list = listed.list();
        Ok(match rows {
            Some(rows) => list.first(rows),
            None => list,
        })
    }
}

#[cfg(test)]
#[path = "show_test_list_use_case_test.rs"]
mod show_test_list_use_case_test;
