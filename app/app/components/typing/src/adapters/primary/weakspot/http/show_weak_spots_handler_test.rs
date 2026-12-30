use axum::Json;
use axum::extract::State;

use super::show_weak_spots;
use crate::adapters::primary::weakspot::http::spot_list_response::SpotListStateResponse;
use crate::lib_test::use_cases;

#[tokio::test]
async fn before_the_first_test_there_are_too_few_samples() {
    let Json(report) = show_weak_spots(State(use_cases())).await;

    assert_eq!(report.words.state, SpotListStateResponse::TooFew);
}
