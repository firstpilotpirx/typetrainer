use axum::Json;
use axum::extract::State;

use super::show_mistakes;
use crate::adapters::primary::weakspot::http::spot_list_response::SpotListStateResponse;
use crate::lib_test::use_cases;

#[tokio::test]
async fn before_the_first_test_no_group_has_enough_samples() {
    let Json(answer) = show_mistakes(State(use_cases())).await;

    let mut states = answer.letters.iter().map(|group| group.mistakes.state);
    assert!(states.all(|state| state == SpotListStateResponse::TooFew));
}
