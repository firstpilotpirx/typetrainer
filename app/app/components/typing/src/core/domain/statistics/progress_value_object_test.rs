use super::ProgressValueObject;

#[test]
fn nothing_typed_is_no_progress() {
    let nothing = ProgressValueObject::default();

    assert_eq!((nothing.now, nothing.before), (None, None));
    assert_eq!(nothing.points, []);
}
