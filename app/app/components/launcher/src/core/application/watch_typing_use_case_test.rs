use std::sync::Arc;

use jiff::{SignedDuration, Timestamp};

use super::WatchTypingUseCase;
use crate::core::application::clock_service::MockClockService;

/// Whether someone types, asked this many seconds after the last change.
fn typing_after(seconds: i64) -> bool {
    let mut clock = MockClockService::new();
    clock
        .expect_now()
        .times(1)
        .return_const(Timestamp::UNIX_EPOCH);
    clock
        .expect_now()
        .return_const(Timestamp::UNIX_EPOCH + SignedDuration::from_secs(seconds));
    let typing = WatchTypingUseCase::new(Arc::new(clock));
    typing.note_change();
    typing.is_typing()
}

#[test]
fn someone_types_for_thirty_seconds_after_a_change() {
    for (seconds, typing) in [(0, true), (30, true), (31, false)] {
        assert_eq!(typing_after(seconds), typing, "{seconds}");
    }
}

#[test]
fn a_clock_set_back_is_no_typing() {
    assert!(!typing_after(-1));
}

#[test]
fn nobody_types_before_the_first_change() {
    let mut clock = MockClockService::new();
    clock.expect_now().return_const(Timestamp::UNIX_EPOCH);

    assert!(!WatchTypingUseCase::new(Arc::new(clock)).is_typing());
}
