//! What other devices of the local network can do.

use super::page_link_value_object::PageLinkValueObject;

/// How other devices reach the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DeviceAccessEnum {
    /// The settings keep the page on this computer.
    Closed,
    /// The page is open at this link.
    Open(PageLinkValueObject),
    /// The settings open the page, but the computer is in no network.
    NoNetwork,
}

#[cfg(test)]
#[path = "device_access_enum_test.rs"]
mod device_access_enum_test;
