//! What happened to a key.

/// A key goes down or up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKindEnum {
    Press,
    Release,
}

#[cfg(test)]
#[path = "key_kind_enum_test.rs"]
mod key_kind_enum_test;
