use jiff::civil::{Date, date};

use super::{PeriodEnum, SlotEnum};

const TODAY: Date = date(2026, 3, 31);

#[test]
fn a_period_ends_today_and_has_one_of_the_same_length_before_it() {
    let days = |period: PeriodEnum| (period.first_day(TODAY), period.first_day_before(TODAY));

    assert_eq!(
        days(PeriodEnum::Day),
        (Some(TODAY), Some(date(2026, 3, 30)))
    );
    assert_eq!(
        days(PeriodEnum::Week),
        (Some(date(2026, 3, 25)), Some(date(2026, 3, 18)))
    );
    assert_eq!(
        days(PeriodEnum::Month),
        (Some(date(2026, 3, 2)), Some(date(2026, 1, 31)))
    );
    assert_eq!(days(PeriodEnum::All), (None, None));
}

#[test]
fn a_year_is_this_calendar_month_and_the_11_before_it() {
    let year = PeriodEnum::Year;

    assert_eq!(year.first_day(TODAY), Some(date(2025, 4, 1)));
    assert_eq!(year.first_day_before(TODAY), Some(date(2024, 4, 1)));
}

#[test]
fn each_period_has_its_slot() {
    let slot = |period: PeriodEnum| period.slot(TODAY, TODAY);

    assert_eq!(slot(PeriodEnum::Day), SlotEnum::Test);
    assert_eq!(slot(PeriodEnum::Week), SlotEnum::Day);
    assert_eq!(slot(PeriodEnum::Month), SlotEnum::TwoDays);
    assert_eq!(slot(PeriodEnum::Year), SlotEnum::Month);
    assert_eq!(slot(PeriodEnum::All), SlotEnum::Day);
}
