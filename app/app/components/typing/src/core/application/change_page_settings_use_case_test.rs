use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::{ChangePageSettingsUseCase, PageSettingsRepository as _};
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;
use crate::lib_test::{ENTER, Outside};

#[test]
fn a_choice_is_kept() {
    let outside: Arc<Outside> = Arc::default();

    let kept = ChangePageSettingsUseCase::new(outside.clone()).execute(ENTER);

    assert_eq!(kept, Ok(()));
    assert!(outside.load().enter_at_line_end);
}

#[test]
fn a_choice_that_cannot_be_written_is_told() {
    let outside: Arc<Outside> = Arc::default();
    outside.full.store(true, Ordering::Relaxed);

    let refused = ChangePageSettingsUseCase::new(outside.clone()).execute(ENTER);

    assert_eq!(refused.unwrap_err().reason, "full");
    assert_eq!(outside.load(), PageSettingsValueObject::default());
}
