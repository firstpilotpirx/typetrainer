use std::path::{Path, PathBuf};

use super::FilesystemSettingsRepository;
use crate::core::application::settings_repository::SettingsRepository as _;

#[test]
fn finds_nothing_in_a_folder_that_does_not_exist() {
    let repository = FilesystemSettingsRepository::new(PathBuf::from("/h"));

    assert_eq!(repository.find(Path::new("/h/s.yaml")), Ok(None));
}
