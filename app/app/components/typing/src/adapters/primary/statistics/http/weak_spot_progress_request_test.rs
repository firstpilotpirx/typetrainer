use axum::extract::Query;

use super::WeakSpotProgressRequest;
use crate::PracticeKindEnum;
use crate::lib_test::spot;

#[test]
fn a_spot_is_named_by_its_kind_and_its_letters() {
    let address = "/?period=all&what=combinations&name=th".parse().unwrap();

    let Query(request) = Query::<WeakSpotProgressRequest>::try_from_uri(&address).unwrap();

    assert_eq!(request.spot(), spot(PracticeKindEnum::Combinations, "th"));
}
