use axum::extract::{Query, State};

use super::show_tests;
use crate::lib_test::use_cases;

#[tokio::test]
async fn without_a_journal_the_list_is_empty() {
    let query = Query::try_from_uri(&"/?period=month&of=practice".parse().unwrap());

    let answer = show_tests(State(use_cases()), query).await.unwrap();

    assert_eq!((answer.0.count, answer.0.rows), (0, Vec::new()));
}
