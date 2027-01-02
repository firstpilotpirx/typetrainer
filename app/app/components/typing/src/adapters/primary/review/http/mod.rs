//! The HTTP calls about the review of tests.

pub(crate) mod corrections_response;
pub(crate) mod finished_test_response;
pub(crate) mod show_test_review_handler;
pub(crate) mod show_tests_handler;
pub(crate) mod test_list_response;
pub(crate) mod test_review_response;
pub(crate) mod test_row_response;

#[cfg(test)]
#[path = "mod_test.rs"]
mod mod_test;
