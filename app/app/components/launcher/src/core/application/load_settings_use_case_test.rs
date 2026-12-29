use std::path::{Path, PathBuf};
use std::sync::Arc;

use mockall::predicate::eq;

use super::LoadSettingsUseCase;
use crate::core::application::settings_error::SettingsError;
use crate::core::application::settings_repository::MockSettingsRepository;
use crate::core::domain::trainer_settings_value_object::TrainerSettingsValueObject;

const USUAL: &str = "/h/usual.yaml";

fn defaults() -> TrainerSettingsValueObject {
    TrainerSettingsValueObject::defaults(Path::new("/h"))
}

fn use_case(
    file: &str,
    found: Result<Option<TrainerSettingsValueObject>, SettingsError>,
) -> LoadSettingsUseCase {
    let mut repository = MockSettingsRepository::new();
    repository
        .expect_find()
        .with(eq(PathBuf::from(file)))
        .once()
        .return_once(|_| found);
    LoadSettingsUseCase::new(Arc::new(repository), PathBuf::from(USUAL), defaults())
}

#[test]
fn takes_the_usual_file_when_none_is_named() {
    let mut own = defaults();
    own.network = true;

    let loaded = use_case(USUAL, Ok(Some(own.clone()))).execute(None);

    assert_eq!(loaded, Ok(own));
}

#[test]
fn takes_the_defaults_when_the_usual_file_is_missing() {
    assert_eq!(use_case(USUAL, Ok(None)).execute(None), Ok(defaults()));
}

#[test]
fn refuses_a_named_file_that_is_missing() {
    let file = PathBuf::from("/h/other.yaml");

    let loaded = use_case("/h/other.yaml", Ok(None)).execute(Some(&file));

    assert_eq!(loaded, Err(SettingsError::Missing { file }));
}

#[test]
fn passes_on_why_the_file_is_refused() {
    let error = SettingsError::Unreadable {
        file: PathBuf::from(USUAL),
        reason: "no rights".to_owned(),
    };

    let loaded = use_case(USUAL, Err(error.clone())).execute(None);

    assert_eq!(loaded, Err(error));
}
