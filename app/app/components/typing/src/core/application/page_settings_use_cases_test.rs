use std::sync::Arc;

use super::PageSettingsUseCases;
use crate::lib_test::{ENTER, Outside};

#[test]
fn a_changed_choice_is_shown() {
    let outside: Arc<Outside> = Arc::default();
    let settings = PageSettingsUseCases::new(outside);

    settings.change.execute(ENTER).unwrap();

    assert!(settings.show.execute().enter_at_line_end);
}
