use axum::extract::{Query, State};

use super::show_spot_statistics;
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_spot_nobody_typed_has_no_progress() {
    let address = "/?period=month&of=tests&what=letters&name=r";
    let query = Query::try_from_uri(&address.parse().unwrap());

    let answer = show_spot_statistics(State(use_cases()), query).await;

    assert_eq!(answer.unwrap().0.points, []);
}
