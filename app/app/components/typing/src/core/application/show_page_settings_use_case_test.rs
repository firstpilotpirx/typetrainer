use std::sync::Arc;

use super::{PageSettingsRepository as _, PageSettingsValueObject, ShowPageSettingsUseCase};
use crate::lib_test::Outside;

#[test]
fn the_kept_choices_are_shown() {
    let outside: Arc<Outside> = Arc::default();
    let show = ShowPageSettingsUseCase::new(outside.clone());
    let chosen = PageSettingsValueObject {
        enter_at_line_end: true,
    };

    let before = show.execute();
    outside.save(chosen).unwrap();

    assert_eq!(before, PageSettingsValueObject::default());
    assert_eq!(show.execute(), chosen);
}
