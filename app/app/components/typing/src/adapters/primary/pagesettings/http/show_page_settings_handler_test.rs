use axum::Json;
use axum::extract::State;

use super::show_page_settings;
use crate::lib_test::use_cases;

#[tokio::test]
async fn without_a_choice_a_line_ends_with_a_space() {
    let Json(settings) = show_page_settings(State(use_cases())).await;

    assert!(!settings.enter_at_line_end);
}
