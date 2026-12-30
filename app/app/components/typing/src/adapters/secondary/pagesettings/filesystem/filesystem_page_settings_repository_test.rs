use std::path::Path;

use super::{FilesystemPageSettingsRepository, PageSettingsRepository as _};
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

#[test]
fn a_folder_that_cannot_exist_keeps_nothing_and_is_named() {
    let settings = FilesystemPageSettingsRepository::new(Path::new("Cargo.toml/journal"));
    let chosen = PageSettingsValueObject {
        enter_at_line_end: true,
    };

    let error = settings.save(chosen).unwrap_err();

    assert_eq!(error.file, "Cargo.toml/journal/page-settings.yaml");
    assert_ne!(error.reason, "");
    assert_eq!(settings.load(), PageSettingsValueObject::default());
}
