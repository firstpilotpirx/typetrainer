//! The description of the calls.

use utoipa::OpenApi;

/// Describes every call about typing tests.
#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        super::show_practice_handler::show_practice,
        super::start_test_handler::start_test,
        super::start_timed_test_handler::start_timed_test,
        super::record_keys_handler::record_keys,
        super::finish_test_handler::finish_test,
        super::show_results_handler::show_results,
    ),
    tags(
        (name = "tests", description = "Typing tests, their keys and their results"),
        (name = "practice", description = "What can be trained"),
    )
)]
pub(crate) struct OpenapiConfig;

#[cfg(test)]
#[path = "openapi_config_test.rs"]
mod openapi_config_test;
