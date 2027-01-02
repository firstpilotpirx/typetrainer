use super::{LessonMarkRequest, LessonMarkValueObject};

#[test]
fn the_group_of_a_mix_can_be_left_out() {
    let read = |body| serde_json::from_str::<LessonMarkRequest>(body).ok();

    let single = LessonMarkValueObject::from(read(r#"{"capitals":true}"#).unwrap());
    assert_eq!((single.capitals, single.mix), (true, None));
    let mix = read(r#"{"capitals":false,"mix":"all"}"#).unwrap().mix;
    assert_eq!(mix.as_deref(), Some("all"));
    assert!(read(r#"{"mix":"all"}"#).is_none());
}
