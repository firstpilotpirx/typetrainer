//! The choices made on the page, as they are written.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_norway::Value;

use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// Every choice of the file; one that is missing or not known counts as not chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PageSettingsRecord {
    #[serde(default, deserialize_with = "known")]
    enter_at_line_end: Option<bool>,
    #[serde(default, deserialize_with = "known")]
    keyboard: Option<String>,
    #[serde(default, deserialize_with = "known")]
    layout: Option<String>,
    #[serde(default, deserialize_with = "known")]
    keyboard_in_lessons: Option<bool>,
    #[serde(default, deserialize_with = "known")]
    keyboard_in_tests: Option<bool>,
}

/// The value of a choice, or nothing when the trainer does not know it.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(choice: D) -> Result<Option<T>, D::Error> {
    let value = Value::deserialize(choice)?;
    Ok(serde_norway::from_value(value).unwrap_or_else(|error| {
        log::warn!("a kept choice of the page is not known and is skipped: {error}");
        None
    }))
}

/// The choice of that name; the normal one when none is kept or the name is not known.
fn chosen<T: Copy + Default, const N: usize>(
    kept: Option<&str>,
    all: [T; N],
    name: fn(T) -> &'static str,
) -> T {
    let Some(kept) = kept else {
        return T::default();
    };
    let found = all.into_iter().find(|&one| name(one) == kept);
    found.unwrap_or_else(|| {
        log::warn!("the kept choice {kept:?} of the page is not known and is skipped");
        T::default()
    })
}

impl From<PageSettingsValueObject> for PageSettingsRecord {
    fn from(settings: PageSettingsValueObject) -> Self {
        Self {
            enter_at_line_end: Some(settings.enter_at_line_end),
            keyboard: Some(settings.keyboard.name().to_owned()),
            layout: Some(settings.layout.name().to_owned()),
            keyboard_in_lessons: Some(settings.keyboard_in_lessons),
            keyboard_in_tests: Some(settings.keyboard_in_tests),
        }
    }
}

impl From<PageSettingsRecord> for PageSettingsValueObject {
    fn from(record: PageSettingsRecord) -> Self {
        Self {
            enter_at_line_end: record.enter_at_line_end.unwrap_or_default(),
            keyboard: chosen(
                record.keyboard.as_deref(),
                KeyboardEnum::ALL,
                KeyboardEnum::name,
            ),
            layout: chosen(record.layout.as_deref(), LayoutEnum::ALL, LayoutEnum::name),
            keyboard_in_lessons: record.keyboard_in_lessons.unwrap_or_default(),
            keyboard_in_tests: record.keyboard_in_tests.unwrap_or_default(),
        }
    }
}

#[cfg(test)]
#[path = "page_settings_record_test.rs"]
mod page_settings_record_test;
