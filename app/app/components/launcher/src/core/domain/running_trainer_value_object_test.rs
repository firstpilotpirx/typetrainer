use super::RunningTrainerValueObject;

#[test]
fn knows_its_own_version_only() {
    let trainer = RunningTrainerValueObject {
        version: "1.2.3".to_owned(),
        typing: false,
    };

    assert!(trainer.is_of("1.2.3"));
    assert!(!trainer.is_of("1.2"));
}
