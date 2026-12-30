use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;

use super::{JournalError, in_background, show_statistics};
use crate::lib_test::use_cases;

#[tokio::test]
async fn without_a_journal_no_test_is_counted() {
    let query = Query::try_from_uri(&"/?period=month&of=tests".parse().unwrap());

    let answer = show_statistics(State(use_cases()), query).await.unwrap();

    assert_eq!(answer.0.tests, 0);
}

#[tokio::test]
async fn a_failed_reading_is_the_fault_of_the_trainer() {
    let failed = in_background(|| {
        Err::<(), _>(JournalError {
            folder: "journal".to_owned(),
            reason: "closed".to_owned(),
        })
    });

    let status = failed.await.unwrap_err().into_response().status();
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
}
