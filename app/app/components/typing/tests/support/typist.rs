//! Types a text the way the page reports it.

use serde_json::{Value, json};

/// The time between the press and the release of a key.
const HOLD_MS: u32 = 20;
const WRONG: &str = "#";

/// Knows the text, the place of the cursor and every key so far.
#[derive(Debug, Default)]
pub(crate) struct Typist {
    text: Vec<(char, usize, usize)>,
    cursor: usize,
    mistakes: Vec<usize>,
    keys: Vec<Value>,
}

impl Typist {
    pub(crate) fn new(words: &[String]) -> Self {
        let mut places = Vec::new();
        for (word, letters) in words.iter().enumerate() {
            let letters = letters.chars().chain([' ']).enumerate();
            places.extend(letters.map(|(position, letter)| (letter, word, position)));
        }
        Self {
            text: places,
            ..Self::default()
        }
    }

    /// Presses and releases the letter of the cursor, or a wrong one.
    pub(crate) fn letter(&mut self, at_ms: u32, right: bool) {
        let expected = self.text[self.cursor].0.to_string();
        self.press(at_ms, if right { &expected } else { WRONG });
        if !right {
            self.mistakes.push(self.cursor);
        }
        self.cursor += 1;
    }

    /// Empties the place before the cursor.
    pub(crate) fn backspace(&mut self, at_ms: u32) {
        self.cursor -= 1;
        self.press(at_ms, "Backspace");
    }

    fn press(&mut self, at_ms: u32, typed: &str) {
        let (expected, word, position) = self.text[self.cursor];
        let correction = typed != "Backspace" && self.mistakes.contains(&self.cursor);
        for (kind, at_ms) in [("press", at_ms), ("release", at_ms + HOLD_MS)] {
            self.keys.push(json!({
                "seq": self.keys.len(),
                "kind": kind,
                "at_ms": at_ms,
                "expected": expected,
                "typed": typed,
                "word": word,
                "position": position,
                "correction": correction && kind == "press",
            }));
        }
    }

    pub(crate) fn keys(&self) -> &[Value] {
        &self.keys
    }
}
