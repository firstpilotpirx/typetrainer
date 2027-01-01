//! Which weak spot the page asks about.

use serde::Deserialize;
use utoipa::IntoParams;

use super::spot_statistics_request::SpotKindRequest;
use super::statistics_request::PeriodRequest;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The choice in the address of the call.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(crate) struct WeakSpotProgressRequest {
    /// The time that is counted; it ends today.
    pub(crate) period: PeriodRequest,
    /// The kind it is of.
    pub(crate) what: SpotKindRequest,
    /// The letter, combination or word itself.
    pub(crate) name: String,
}

impl WeakSpotProgressRequest {
    pub(crate) fn spot(&self) -> SpotKeyValueObject {
        SpotKeyValueObject::new(self.what.into(), self.name.clone())
    }
}

#[cfg(test)]
#[path = "weak_spot_progress_request_test.rs"]
mod weak_spot_progress_request_test;
