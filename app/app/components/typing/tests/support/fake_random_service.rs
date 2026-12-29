//! Numbers that are known before.

use std::sync::atomic::{AtomicU64, Ordering};

use typing::{RandomError, RandomService};

/// Counts up from 0.
#[derive(Debug, Default)]
pub(crate) struct FakeRandomService(AtomicU64);

impl RandomService for FakeRandomService {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(self.0.fetch_add(1, Ordering::Relaxed))
    }
}
