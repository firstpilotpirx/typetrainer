//! The description of the calls.

use utoipa::OpenApi;

/// Describes the trainer and its own calls.
#[derive(Debug, OpenApi)]
#[openapi(
    info(
        title = "typetrainer",
        description = "The calls between the page and the program of the touch-typing trainer.",
        contact(name = "typetrainer"),
        license(name = "MIT OR Apache-2.0", identifier = "MIT OR Apache-2.0"),
    ),
    servers((url = "/", description = "The running trainer")),
    paths(
        super::show_status_handler::show_status,
        super::show_version_handler::show_version
    ),
    tags((name = "trainer", description = "The program itself"))
)]
pub(crate) struct OpenapiConfig;

#[cfg(test)]
#[path = "openapi_config_test.rs"]
mod openapi_config_test;
