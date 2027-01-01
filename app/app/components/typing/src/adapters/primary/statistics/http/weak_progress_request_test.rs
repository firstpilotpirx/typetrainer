use axum::extract::Query;

use super::{PeriodRequest, WeakProgressRequest};

#[test]
fn a_kind_of_typing_is_not_taken() {
    let read = |query: &str| {
        let address = format!("/?{query}").parse().unwrap();
        Query::<WeakProgressRequest>::try_from_uri(&address)
    };

    assert!(matches!(
        read("period=week").unwrap().period,
        PeriodRequest::Week
    ));
    assert!(read("period=week&of=tests").is_err());
}
