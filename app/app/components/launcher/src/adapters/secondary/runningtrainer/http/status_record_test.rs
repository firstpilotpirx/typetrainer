use super::trainer;

#[test]
fn reads_a_trainer_of_any_version() {
    let typing = |answer| trainer(answer).map(|trainer| (trainer.version, trainer.typing));

    assert_eq!(
        typing(r#"{"name":"typetrainer","version":"9.0.0","typing":true,"more":1}"#),
        Some(("9.0.0".to_owned(), true))
    );
    assert_eq!(
        typing(r#"{"name":"typetrainer","version":"0.11.0"}"#),
        Some(("0.11.0".to_owned(), false))
    );
}

#[test]
fn another_program_is_no_trainer() {
    for other in [r#"{"name":"other","version":"1"}"#, "[]", "<html>", ""] {
        assert_eq!(trainer(other), None, "{other}");
    }
}
