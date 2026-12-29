use std::path::Path;

use super::TrainerSettingsValueObject;

#[test]
fn keeps_to_this_computer_and_the_users_data_folder_by_default() {
    let settings = TrainerSettingsValueObject::defaults(Path::new("/h"));

    assert_eq!(settings.port(), 4747);
    assert!(!settings.network());
    assert_eq!(
        settings.journal_folder(),
        Path::new("/h/.local/share/typetrainer")
    );
    assert_eq!(settings.words_file(), None);
}
