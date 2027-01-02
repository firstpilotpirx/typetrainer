use axum::extract::Query;

use super::{LayoutRequest, ShowLessonsRequest};

#[test]
fn the_layout_can_be_left_out() {
    let read = |query: &str| {
        let address = format!("/{query}").parse().unwrap();
        Query::<ShowLessonsRequest>::try_from_uri(&address).map(|Query(request)| request.layout)
    };

    assert!(read("").unwrap().is_none());
    let colemak = read("?layout=colemak").unwrap();
    assert!(matches!(colemak, Some(LayoutRequest::Colemak)));
    assert!(read("?rows=colemak").is_err());
}
