use std::sync::Arc;

use super::{PeriodEnum, StatisticsKindEnum, StatisticsPorts};
use crate::core::domain::statistics::mod_test::question;
use crate::lib_test::Outside;

#[test]
fn a_question_is_about_a_period_that_ends_today() {
    let outside = Arc::new(Outside::default());
    let ports = StatisticsPorts {
        journal: outside.clone(),
        today: outside,
    };

    let asked = ports.question(PeriodEnum::Week, StatisticsKindEnum::Tests);

    assert_eq!(asked, question(PeriodEnum::Week));
}
