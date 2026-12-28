use super::RandomError;

#[test]
fn the_error_holds_the_reason() {
    let error = RandomError {
        reason: "not ready".to_owned(),
    };

    assert_eq!(
        error.to_string(),
        "the computer gave no random number: not ready"
    );
}
