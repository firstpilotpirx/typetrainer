//! Where the letters are on the keyboard of the user.

/// The keys of a row with its signs, from left to right.
const KEYS: usize = 10;
/// The keys of a row under the left hand.
const LEFT_KEYS: usize = 5;
/// The places of each row in the order to learn them: the strong fingers first, 0 is the leftmost.
const LESSON_ORDER: [[usize; KEYS]; 3] = [
    [3, 6, 2, 7, 1, 8, 4, 5, 0, 9],
    [3, 6, 2, 7, 1, 0, 8, 9, 4, 5],
    [3, 6, 2, 5, 4, 1, 0, 7, 8, 9],
];

/// The layout of the letters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum LayoutEnum {
    #[default]
    Qwerty,
    Colemak,
    ColemakDh,
    Dvorak,
}

impl LayoutEnum {
    pub(crate) const ALL: [Self; 4] = [Self::Qwerty, Self::Colemak, Self::ColemakDh, Self::Dvorak];

    /// How the kept choices name the layout.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Qwerty => "qwerty",
            Self::Colemak => "colemak",
            Self::ColemakDh => "colemak_dh",
            Self::Dvorak => "dvorak",
        }
    }

    /// The ten keys of the top, the home and the bottom row.
    fn keys(self) -> [[char; KEYS]; 3] {
        match self {
            Self::Qwerty => [
                ['q', 'w', 'e', 'r', 't', 'y', 'u', 'i', 'o', 'p'],
                ['a', 's', 'd', 'f', 'g', 'h', 'j', 'k', 'l', ';'],
                ['z', 'x', 'c', 'v', 'b', 'n', 'm', ',', '.', '/'],
            ],
            Self::Colemak => [
                ['q', 'w', 'f', 'p', 'g', 'j', 'l', 'u', 'y', ';'],
                ['a', 'r', 's', 't', 'd', 'h', 'n', 'e', 'i', 'o'],
                ['z', 'x', 'c', 'v', 'b', 'k', 'm', ',', '.', '/'],
            ],
            Self::ColemakDh => [
                ['q', 'w', 'f', 'p', 'b', 'j', 'l', 'u', 'y', ';'],
                ['a', 'r', 's', 't', 'g', 'm', 'n', 'e', 'i', 'o'],
                ['z', 'x', 'c', 'd', 'v', 'k', 'h', ',', '.', '/'],
            ],
            Self::Dvorak => [
                ['\'', ',', '.', 'p', 'y', 'f', 'g', 'c', 'r', 'l'],
                ['a', 'o', 'e', 'u', 'i', 'd', 'h', 't', 'n', 's'],
                [';', 'q', 'j', 'k', 'x', 'b', 'm', 'w', 'v', 'z'],
            ],
        }
    }

    /// The letters of the top, the home and the bottom row from left to right.
    pub(crate) fn rows(self) -> [String; 3] {
        self.keys().map(letters)
    }

    /// The same rows, each in the order of its lessons.
    pub(crate) fn lesson_rows(self) -> [String; 3] {
        let [top, home, bottom] = self.keys();
        let [of_top, of_home, of_bottom] = LESSON_ORDER;
        [(top, of_top), (home, of_home), (bottom, of_bottom)]
            .map(|(keys, order)| letters(order.map(|place| keys[place])))
    }

    /// The letters of the left and of the right hand, row by row.
    pub(crate) fn hands(self) -> [String; 2] {
        let rows = self.keys();
        let of_hand = |is_left: bool| {
            let halves = rows.iter().map(|row| {
                let (left, right) = row.split_at(LEFT_KEYS);
                if is_left { left } else { right }
            });
            letters(halves.flatten().copied())
        };
        [of_hand(true), of_hand(false)]
    }
}

/// The keys without the signs among them.
fn letters(keys: impl IntoIterator<Item = char>) -> String {
    keys.into_iter().filter(char::is_ascii_alphabetic).collect()
}

#[cfg(test)]
#[path = "layout_enum_test.rs"]
mod layout_enum_test;
