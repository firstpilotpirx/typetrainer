//! How something went over a period.

use super::figures_value_object::FiguresValueObject;
use super::progress_point_value_object::ProgressPointValueObject;

/// The numbers of the period and of the one before it, each when something was typed in it, and
/// the points of the period, the oldest first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ProgressValueObject {
    pub(crate) now: Option<FiguresValueObject>,
    pub(crate) before: Option<FiguresValueObject>,
    pub(crate) points: Vec<ProgressPointValueObject>,
}

#[cfg(test)]
#[path = "progress_value_object_test.rs"]
mod progress_value_object_test;
