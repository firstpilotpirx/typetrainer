use jiff::Timestamp;
use jiff::tz::TimeZone;

use super::OsTodayService;
use crate::core::application::today_service::TodayService as _;

#[test]
fn today_is_the_date_in_the_time_zone_of_the_computer() {
    let date = || {
        Timestamp::now()
            .to_zoned_datetime(TimeZone::system())
            .date()
    };
    let before = date();

    let today = OsTodayService.today();

    assert!((before..=date()).contains(&today), "{today}");
}
