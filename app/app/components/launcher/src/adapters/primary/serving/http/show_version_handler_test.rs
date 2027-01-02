use axum::extract::State;

use super::show_version;
use crate::adapters::primary::serving::http::version_response::VersionResponse;

#[tokio::test]
async fn answers_with_the_version_of_the_program() {
    let answer = show_version(State("1.2.3".into())).await;

    assert_eq!(answer.0, VersionResponse::new("1.2.3"));
}
