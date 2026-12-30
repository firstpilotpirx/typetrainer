//! The choices made on the page, as they are written.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};
use serde_norway::Value;

use crate::core::domain::keyboard_enum::KeyboardEnum;
use crate::core::domain::layout_enum::LayoutEnum;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// The shape of the keyboard; a Dactyl is split and named by its rows and columns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum KeyboardRecord {
    Standard,
    #[serde(rename = "dactyl_3x5")]
    Dactyl3x5,
    #[serde(rename = "dactyl_3x6")]
    Dactyl3x6,
    #[serde(rename = "dactyl_4x6")]
    Dactyl4x6,
}

impl From<KeyboardRecord> for KeyboardEnum {
    fn from(keyboard: KeyboardRecord) -> Self {
        match keyboard {
            KeyboardRecord::Standard => Self::Standard,
            KeyboardRecord::Dactyl3x5 => Self::Dactyl3x5,
            KeyboardRecord::Dactyl3x6 => Self::Dactyl3x6,
            KeyboardRecord::Dactyl4x6 => Self::Dactyl4x6,
        }
    }
}

impl From<KeyboardEnum> for KeyboardRecord {
    fn from(keyboard: KeyboardEnum) -> Self {
        match keyboard {
            KeyboardEnum::Standard => Self::Standard,
            KeyboardEnum::Dactyl3x5 => Self::Dactyl3x5,
            KeyboardEnum::Dactyl3x6 => Self::Dactyl3x6,
            KeyboardEnum::Dactyl4x6 => Self::Dactyl4x6,
        }
    }
}

/// The places of the letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum LayoutRecord {
    Qwerty,
    Colemak,
    ColemakDh,
}

impl From<LayoutRecord> for LayoutEnum {
    fn from(layout: LayoutRecord) -> Self {
        match layout {
            LayoutRecord::Qwerty => Self::Qwerty,
            LayoutRecord::Colemak => Self::Colemak,
            LayoutRecord::ColemakDh => Self::ColemakDh,
        }
    }
}

impl From<LayoutEnum> for LayoutRecord {
    fn from(layout: LayoutEnum) -> Self {
        match layout {
            LayoutEnum::Qwerty => Self::Qwerty,
            LayoutEnum::Colemak => Self::Colemak,
            LayoutEnum::ColemakDh => Self::ColemakDh,
        }
    }
}

/// Every choice of the file; one that is missing or not known counts as not chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PageSettingsRecord {
    #[serde(default, deserialize_with = "known")]
    enter_at_line_end: Option<bool>,
    #[serde(default, deserialize_with = "known")]
    keyboard: Option<KeyboardRecord>,
    #[serde(default, deserialize_with = "known")]
    layout: Option<LayoutRecord>,
}

/// The value of a choice, or nothing when the trainer does not know it.
fn known<'de, D: Deserializer<'de>, T: DeserializeOwned>(choice: D) -> Result<Option<T>, D::Error> {
    let value = Value::deserialize(choice)?;
    Ok(serde_norway::from_value(value).unwrap_or_else(|error| {
        log::warn!("a kept choice of the page is not known and is skipped: {error}");
        None
    }))
}

impl From<PageSettingsValueObject> for PageSettingsRecord {
    fn from(settings: PageSettingsValueObject) -> Self {
        Self {
            enter_at_line_end: Some(settings.enter_at_line_end),
            keyboard: Some(settings.keyboard.into()),
            layout: Some(settings.layout.into()),
        }
    }
}

impl From<PageSettingsRecord> for PageSettingsValueObject {
    fn from(record: PageSettingsRecord) -> Self {
        Self {
            enter_at_line_end: record.enter_at_line_end.unwrap_or_default(),
            keyboard: record.keyboard.map(KeyboardEnum::from).unwrap_or_default(),
            layout: record.layout.map(LayoutEnum::from).unwrap_or_default(),
        }
    }
}

#[cfg(test)]
#[path = "page_settings_record_test.rs"]
mod page_settings_record_test;
