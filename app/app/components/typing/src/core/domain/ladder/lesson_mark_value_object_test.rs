use super::LessonMarkValueObject;

#[test]
fn a_mix_is_known_by_its_group() {
    let single = LessonMarkValueObject {
        capitals: false,
        mix: None,
    };
    let mix = LessonMarkValueObject {
        mix: Some("home-row".to_owned()),
        ..single.clone()
    };

    assert_ne!(single, mix);
}
