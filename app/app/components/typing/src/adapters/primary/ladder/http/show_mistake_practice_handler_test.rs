use axum::Json;
use axum::extract::State;

use super::show_mistake_practice;
use crate::adapters::primary::weakspot::http::spot_list_response::SpotListStateResponse;
use crate::lib_test::use_cases;

#[tokio::test]
async fn before_the_first_test_there_are_too_few_samples() {
    let Json(answer) = show_mistake_practice(State(use_cases())).await;

    for list in [answer.all, answer.letters, answer.symbols] {
        assert_eq!(list.state, SpotListStateResponse::TooFew);
        assert_eq!(list.mistakes, []);
    }
}
