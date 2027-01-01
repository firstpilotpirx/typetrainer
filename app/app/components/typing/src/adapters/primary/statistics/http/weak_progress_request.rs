//! Which weak spots the page asks for.

use serde::Deserialize;
use utoipa::IntoParams;

use super::statistics_request::PeriodRequest;

/// The choice in the address of the call.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakProgressRequest {
    /// The time that is counted; it ends today.
    pub(crate) period: PeriodRequest,
}

#[cfg(test)]
#[path = "weak_progress_request_test.rs"]
mod weak_progress_request_test;
