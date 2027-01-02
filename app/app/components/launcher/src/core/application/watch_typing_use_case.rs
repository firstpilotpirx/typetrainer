//! Knows whether someone is typing.

use std::sync::{Arc, Mutex, PoisonError};

use jiff::{SignedDuration, Timestamp};

use super::clock_service::ClockService;

/// The page sends its keys every second; a longer silence is no typing.
const LONGEST_SILENCE: SignedDuration = SignedDuration::from_secs(30);

/// Remembers the last change the page sent.
pub(crate) struct WatchTypingUseCase {
    clock: Arc<dyn ClockService>,
    last_change: Mutex<Option<Timestamp>>,
}

impl WatchTypingUseCase {
    pub(crate) fn new(clock: Arc<dyn ClockService>) -> Self {
        Self {
            clock,
            last_change: Mutex::new(None),
        }
    }

    /// The page has just sent a change.
    pub(crate) fn note_change(&self) {
        let now = self.clock.now();
        *self
            .last_change
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = Some(now);
    }

    /// Whether a change came a short time ago.
    pub(crate) fn is_typing(&self) -> bool {
        let last_change = *self
            .last_change
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        last_change.is_some_and(|last_change| {
            let silence = self.clock.now().duration_since(last_change);
            (SignedDuration::ZERO..=LONGEST_SILENCE).contains(&silence)
        })
    }
}

#[cfg(test)]
#[path = "watch_typing_use_case_test.rs"]
mod watch_typing_use_case_test;
