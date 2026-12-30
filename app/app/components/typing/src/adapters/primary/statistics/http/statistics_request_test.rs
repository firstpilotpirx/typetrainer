use axum::extract::Query;

use super::{PeriodEnum, StatisticsKindEnum, StatisticsRequest};

#[test]
fn every_choice_of_the_address_is_known() {
    let choice = |period: &str, of: &str| {
        let address = format!("/?period={period}&of={of}").parse().unwrap();
        let Query(request) = Query::<StatisticsRequest>::try_from_uri(&address).unwrap();
        (request.period.into(), request.of.into())
    };

    assert_eq!(
        ["day", "week", "month", "year", "all"].map(|period| choice(period, "tests")),
        [
            PeriodEnum::Day,
            PeriodEnum::Week,
            PeriodEnum::Month,
            PeriodEnum::Year,
            PeriodEnum::All,
        ]
        .map(|period| (period, StatisticsKindEnum::Tests))
    );
    assert_eq!(choice("day", "practice").1, StatisticsKindEnum::Practice);
}
