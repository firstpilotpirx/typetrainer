//! The kept choices of the page.

use super::page_settings_error::PageSettingsError;
use crate::core::domain::page_settings_change_value_object::PageSettingsChangeValueObject;
use crate::core::domain::page_settings_value_object::PageSettingsValueObject;

/// Holds the last choices made on the page.
pub trait PageSettingsRepository: Send + Sync + std::fmt::Debug {
    /// The kept choices; the normal ones when none are kept or they cannot be read.
    fn load(&self) -> PageSettingsValueObject;

    /// Keeps the changed choices beside the ones that stay; two changes at once both count.
    ///
    /// # Errors
    ///
    /// Fails when they cannot be written; the choices before stay.
    fn change(&self, change: PageSettingsChangeValueObject) -> Result<(), PageSettingsError>;
}
