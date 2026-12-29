use super::TRAINER_NAME;

/// A trainer of another version must still be recognised.
#[test]
fn never_changes() {
    assert_eq!(TRAINER_NAME, "typetrainer");
}
