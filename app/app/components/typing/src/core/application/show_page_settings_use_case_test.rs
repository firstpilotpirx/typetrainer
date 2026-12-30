use std::sync::Arc;

use super::{PageSettingsRepository as _, PageSettingsValueObject, ShowPageSettingsUseCase};
use crate::lib_test::{ENTER, Outside};

#[test]
fn the_kept_choices_are_shown() {
    let outside: Arc<Outside> = Arc::default();
    let show = ShowPageSettingsUseCase::new(outside.clone());

    let before = show.execute();
    outside.change(ENTER).unwrap();

    assert_eq!(before, PageSettingsValueObject::default());
    assert!(show.execute().enter_at_line_end);
}
