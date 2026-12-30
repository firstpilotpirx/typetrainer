use std::path::Path;

use super::{FilesystemPageSettingsRepository, PageSettingsRepository as _};
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;
use crate::lib_test::ENTER;

#[test]
fn a_folder_that_cannot_exist_keeps_nothing_and_is_named() {
    let settings = FilesystemPageSettingsRepository::new(Path::new("Cargo.toml/journal"));

    let error = settings.change(ENTER).unwrap_err();

    assert_eq!(error.file, "Cargo.toml/journal/page-settings.yaml");
    assert_ne!(error.reason, "");
    assert_eq!(settings.load(), PageSettingsValueObject::default());
}
