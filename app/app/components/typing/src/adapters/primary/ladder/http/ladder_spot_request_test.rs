use super::{LadderSpotRequest, SpotKeyValueObject};
use crate::PracticeKindEnum;
use crate::lib_test::spot;

#[test]
fn only_a_kind_and_a_name_make_a_mistake() {
    let read = |body| serde_json::from_str::<LadderSpotRequest>(body).ok();

    let brace = read(r#"{"what":"symbols","name":"{"}"#).unwrap();
    assert_eq!(
        SpotKeyValueObject::from(brace),
        spot(PracticeKindEnum::Symbols, "{")
    );
    assert!(read(r#"{"what":"symbols"}"#).is_none());
    assert!(read(r#"{"what":"symbols","name":"{","right":1}"#).is_none());
}
