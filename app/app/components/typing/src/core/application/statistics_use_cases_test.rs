use crate::core::domain::statistics::period_enum::PeriodEnum;
use crate::core::domain::statistics::statistics_kind_enum::StatisticsKindEnum;
use crate::lib_test::use_cases;

#[test]
fn every_view_answers_without_a_journal() {
    let statistics = &use_cases().statistics;
    let (period, of) = (PeriodEnum::All, StatisticsKindEnum::Tests);

    assert_eq!(
        statistics.typing.execute(period, of, None).unwrap().tests,
        0
    );
    assert!(
        !statistics
            .weak
            .execute(period, None)
            .unwrap()
            .letters
            .judged
    );
    assert_eq!(statistics.tests.execute(period, of, None).unwrap().count, 0);
}
