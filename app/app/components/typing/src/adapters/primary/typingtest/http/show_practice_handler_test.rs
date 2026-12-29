use axum::Json;
use axum::extract::State;

use super::show_practice;
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_group_without_a_word_is_shown_as_not_available() {
    let Json(answer) = show_practice(State(use_cases())).await;

    let medium_and_long: Vec<bool> = answer.words[2..]
        .iter()
        .map(|group| group.available)
        .collect();
    assert_eq!(medium_and_long, [true, false]);
}
