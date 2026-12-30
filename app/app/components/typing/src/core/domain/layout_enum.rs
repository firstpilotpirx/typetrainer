//! Where the letters are on the keyboard of the user.

/// The layout of the letters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LayoutEnum {
    #[default]
    Qwerty,
    Colemak,
    ColemakDh,
}

impl LayoutEnum {
    pub(crate) const ALL: [Self; 3] = [Self::Qwerty, Self::Colemak, Self::ColemakDh];

    /// How the kept choices name the layout.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Qwerty => "qwerty",
            Self::Colemak => "colemak",
            Self::ColemakDh => "colemak_dh",
        }
    }
}

#[cfg(test)]
#[path = "layout_enum_test.rs"]
mod layout_enum_test;
