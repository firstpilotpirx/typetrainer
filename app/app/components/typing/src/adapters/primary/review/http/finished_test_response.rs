//! What every answer about one finished test tells.

use utoipa::openapi::Object;

use crate::adapters::primary::statistics::http::figures_response::percent;

/// How the API describes the accuracy of a test.
pub(crate) fn accuracy() -> Object {
    percent("Percent of the letter presses that were right.")
}

/// A record about one finished test, with its own fields before and after those every one has.
macro_rules! record_of_a_finished_test {
    ($(#[$about:meta])* pub(crate) struct $name:ident { $($first:tt)* } { $($last:tt)* }) => {
        $(#[$about])*
        pub(crate) struct $name {
            $($first)*
            /// The time of its first letter.
            pub(crate) started_at: String,
            /// How long it lasted.
            pub(crate) seconds: u32,
            /// Words per minute.
            #[schema(minimum = 0)]
            pub(crate) speed: f64,
            /// Percent of the letter presses that were right.
            #[schema(schema_with = accuracy)]
            pub(crate) accuracy: f64,
            $($last)*
        }
    };
}
pub(crate) use record_of_a_finished_test;

#[cfg(test)]
#[path = "finished_test_response_test.rs"]
mod finished_test_response_test;
