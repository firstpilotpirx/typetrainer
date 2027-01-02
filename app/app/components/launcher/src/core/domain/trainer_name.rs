//! The name the trainer answers with.

/// Tells a running trainer from another program.
pub(crate) const TRAINER_NAME: &str = "typetrainer";

/// Stands before the link a started trainer prints; the permanent run finds its port by it.
pub(crate) const RUNNING: &str = "is running:";

#[cfg(test)]
#[path = "trainer_name_test.rs"]
mod trainer_name_test;
