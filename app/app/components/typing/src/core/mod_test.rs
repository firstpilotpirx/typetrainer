//! The questions the unit tests of the statistics ask.

use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::core::domain::statistics::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::lib_test::TODAY;

/// The question about the tests of a period that ends on 30 June 2026.
pub(crate) fn question(period: PeriodEnum) -> StatisticsQuestionValueObject {
    StatisticsQuestionValueObject {
        period,
        of: StatisticsKindEnum::Tests,
        today: TODAY,
    }
}

/// The same question about practice, or about tests and practice together.
pub(crate) fn question_of(
    period: PeriodEnum,
    of: StatisticsKindEnum,
) -> StatisticsQuestionValueObject {
    StatisticsQuestionValueObject {
        of,
        ..question(period)
    }
}
