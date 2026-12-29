//! The port the page is served on.

/// A port a program may open without special rights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PortValueObject(u16);

impl PortValueObject {
    /// The port used when the settings name none.
    pub(crate) const DEFAULT: Self = Self(4747);
    /// The lowest port the settings may name.
    pub(crate) const LOWEST: u16 = 1024;

    /// The number of the port.
    #[must_use]
    pub(crate) const fn number(self) -> u16 {
        self.0
    }

    /// The port with this number, or nothing when the trainer may not use it.
    #[must_use]
    pub(crate) fn from_number(number: u64) -> Option<Self> {
        u16::try_from(number)
            .ok()
            .filter(|&port| port >= Self::LOWEST)
            .map(Self)
    }
}

#[cfg(test)]
#[path = "port_value_object_test.rs"]
mod port_value_object_test;
