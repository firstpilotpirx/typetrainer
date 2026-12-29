//! The link of the page.

use std::fmt;

/// How the page is reached; the trainer is used without certificates.
pub(crate) const SCHEME: &str = "http";

/// A link the user can open in a browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PageLinkValueObject(String);

impl PageLinkValueObject {
    /// The page at this address and port.
    pub(crate) fn of(address: &str, port: u16) -> Self {
        Self(format!("{SCHEME}://{address}:{port}"))
    }
}

impl fmt::Display for PageLinkValueObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
#[path = "page_link_value_object_test.rs"]
mod page_link_value_object_test;
