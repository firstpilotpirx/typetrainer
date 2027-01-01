use axum::extract::{Query, State};

use super::show_weak_progress;
use crate::lib_test::use_cases;

#[tokio::test]
async fn without_a_journal_nothing_is_judged() {
    let query = Query::try_from_uri(&"/?period=month".parse().unwrap());

    let answer = show_weak_progress(State(use_cases()), query).await.unwrap();

    assert!(!answer.0.letters.judged);
    assert_eq!(answer.0.words.rows, []);
}
