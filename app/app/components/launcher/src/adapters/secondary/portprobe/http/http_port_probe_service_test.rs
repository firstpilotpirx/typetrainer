use super::is_trainer;

#[test]
fn knows_a_trainer_of_any_version_by_its_name() {
    assert!(is_trainer(r#"{"name":"typetrainer","version":"9.0.0"}"#));
    assert!(is_trainer(r#"{"name":"typetrainer","more":1}"#));
    for other in [r#"{"name":"other"}"#, "[]", "<html>", ""] {
        assert!(!is_trainer(other), "{other}");
    }
}
