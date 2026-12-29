use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::show_test_weak_spots;
use crate::lib_test::use_cases;

#[tokio::test]
async fn an_id_that_is_none_and_an_unknown_test_have_no_report() {
    for id in ["none", "000000000000000000000000000000aa"] {
        let refused = show_test_weak_spots(State(use_cases()), Path(id.to_owned())).await;

        let answer = refused.unwrap_err().into_response();
        assert_eq!(answer.status(), StatusCode::NOT_FOUND, "{id}");
    }
}
