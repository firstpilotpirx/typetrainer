use axum::extract::{Query, State};

use super::show_weak_spot_progress;
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_spot_nobody_typed_has_no_line() {
    let address = "/?period=month&what=letters&name=r".parse().unwrap();
    let query = Query::try_from_uri(&address);

    let answer = show_weak_spot_progress(State(use_cases()), query).await;

    assert_eq!(answer.unwrap().0.points, []);
}
