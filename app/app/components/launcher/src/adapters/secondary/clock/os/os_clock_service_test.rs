use jiff::Timestamp;

use super::OsClockService;
use crate::core::application::clock_service::ClockService as _;

#[test]
fn tells_the_time_of_the_computer() {
    let before = Timestamp::now();

    let now = OsClockService.now();

    assert!((before..=Timestamp::now()).contains(&now), "{now}");
}
