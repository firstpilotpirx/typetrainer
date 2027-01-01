//! The review of one test: its text with every slip, and what correcting them cost.

pub(crate) mod corrections_value_object;
pub(crate) mod marked_run_value_object;
pub(crate) mod mistake_value_object;
pub(crate) mod place_mark_enum;
pub(crate) mod reviewed_test_value_object;
pub(crate) mod reviewed_text_value_object;
pub(crate) mod slip_value_object;
pub(crate) mod slips_value_object;
pub(crate) mod test_list_entity;
pub(crate) mod test_list_value_object;
pub(crate) mod test_review_domain_service;
pub(crate) mod test_review_value_object;
pub(crate) mod test_row_value_object;

#[cfg(test)]
#[path = "mod_test.rs"]
pub(crate) mod mod_test;
