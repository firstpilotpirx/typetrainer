//! Statistics over time: how the typing of a period went, as a whole and for every letter,
//! combination and word.

pub(crate) mod chosen_test_value_object;
pub(crate) mod chosen_tests_entity;
pub(crate) mod figures_value_object;
pub(crate) mod period_enum;
pub(crate) mod period_part_enum;
pub(crate) mod period_sums_value_object;
pub(crate) mod progress_point_value_object;
pub(crate) mod progress_value_object;
pub(crate) mod slot_enum;
pub(crate) mod spot_row_value_object;
pub(crate) mod spot_statistics_entity;
pub(crate) mod spot_table_value_object;
pub(crate) mod statistics_entity;
pub(crate) mod statistics_kind_enum;
pub(crate) mod statistics_question_value_object;
pub(crate) mod statistics_value_object;
pub(crate) mod weighted_result_value_object;

#[cfg(test)]
#[path = "mod_test.rs"]
pub(crate) mod mod_test;
