use axum::extract::Query;

use super::{PracticeKindEnum, SpotKeyValueObject, SpotStatisticsRequest};

#[test]
fn a_spot_is_named_by_its_table_and_its_letters() {
    let spot = |what: &str, name: &str| {
        let address = format!("/?period=all&of=tests&what={what}&name={name}");
        let address = address.parse().unwrap();
        let Query(request) = Query::<SpotStatisticsRequest>::try_from_uri(&address).unwrap();
        request.spot()
    };
    let key = |kind, name: &str| SpotKeyValueObject::new(kind, name.to_owned());

    assert_eq!(
        spot("letters", "%C3%A9"),
        key(PracticeKindEnum::Letters, "é")
    );
    assert_eq!(
        spot("combinations", "th"),
        key(PracticeKindEnum::Combinations, "th")
    );
    assert_eq!(
        spot("words", "their"),
        key(PracticeKindEnum::Words, "their")
    );
}
