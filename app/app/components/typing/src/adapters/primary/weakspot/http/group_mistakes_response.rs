//! What practice by mistakes of one group trains.

use serde::Serialize;
use utoipa::ToSchema;

use super::spot_list_response::SpotListResponse;

/// A group of practice with the worst mistakes of the user in it.
#[derive(Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(crate) struct GroupMistakesResponse {
    /// The name of the group in the calls.
    pub(crate) id: String,
    pub(crate) mistakes: SpotListResponse,
}

#[cfg(test)]
#[path = "group_mistakes_response_test.rs"]
mod group_mistakes_response_test;
