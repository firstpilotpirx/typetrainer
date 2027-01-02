use std::time::Duration;

use jiff::Timestamp;

use super::OsClockService;
use crate::core::application::clock_service::ClockService as _;

#[test]
fn tells_the_time_of_the_computer() {
    let before = Timestamp::now();

    let now = OsClockService.now();

    assert!((before..=Timestamp::now()).contains(&now), "{now}");
}

#[tokio::test]
async fn a_pause_lets_the_time_pass() {
    let before = Timestamp::now();

    OsClockService.pause(Duration::from_millis(20)).await;

    assert!(
        Timestamp::now().duration_since(before) >= Duration::from_millis(20).try_into().unwrap()
    );
}
