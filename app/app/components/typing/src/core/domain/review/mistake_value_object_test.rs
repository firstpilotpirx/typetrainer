use super::MistakeValueObject;

#[test]
fn a_corrected_mistake_is_not_one_left_wrong() {
    let corrected = MistakeValueObject {
        word: "through".to_owned(),
        at: 3,
        needed: "o".to_owned(),
        typed: "p".to_owned(),
        erased: 1,
        corrected: true,
    };
    let left = MistakeValueObject {
        corrected: false,
        ..corrected.clone()
    };

    assert_ne!(corrected, left);
}
