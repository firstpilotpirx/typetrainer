//! Lists the tests of a period.

use super::journal_error::JournalError;
use super::statistics_ports::StatisticsPorts;
use crate::core::domain::review::test_list_entity::TestListEntity;
use crate::core::domain::review::test_list_value_object::TestListValueObject;
use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;

/// Counts the journal anew for each question about a period that ends today.
#[derive(Debug)]
pub(crate) struct ShowTestListUseCase {
    ports: StatisticsPorts,
}

impl ShowTestListUseCase {
    pub(crate) fn new(ports: StatisticsPorts) -> Self {
        Self { ports }
    }

    /// The finished tests or practices with the numbers of correction of all of them; every row or
    /// only so many of the newest.
    pub(crate) fn execute(
        &self,
        period: PeriodEnum,
        of: StatisticsKindEnum,
        rows: Option<usize>,
    ) -> Result<TestListValueObject, JournalError> {
        let mut listed = TestListEntity::new(self.ports.question(period, of));
        self.ports
            .journal
            .read(&mut |record| listed.apply(record))?;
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
