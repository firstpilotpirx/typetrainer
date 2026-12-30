use super::PageSettingsError;

#[test]
fn the_error_names_the_file_and_the_reason() {
    let error = PageSettingsError {
        file: "choices.yaml".to_owned(),
        reason: "no access".to_owned(),
    };

    assert_eq!(
        error.to_string(),
        "the choices of the page cannot be kept in choices.yaml: no access"
    );
}
