//! Types a text the way the page reports it.

use serde_json::{Value, json};

/// The time between the press and the release of a key.
const HOLD_MS: u32 = 20;
const WRONG: char = '#';
/// How the page names Enter at the end of a line.
pub(crate) const ENTER: char = '↵';
/// How many words of a made-up text stand in a line.
pub(crate) const WORDS_IN_LINE: usize = 2;

/// Knows the text, the place of the cursor and every key so far.
#[derive(Debug, Default)]
pub(crate) struct Typist {
    /// Whether the page asks for Enter at the end of a line.
    pub(crate) enter_at_line_end: bool,
    text: Vec<(char, usize, usize)>,
    cursor: usize,
    mistakes: Vec<usize>,
    keys: Vec<Value>,
    /// When `write` types its next letter.
    clock_ms: u32,
}

impl Typist {
    /// Puts the user in front of a new text.
    pub(crate) fn face(&mut self, words: &[String]) {
        *self = Self {
            enter_at_line_end: self.enter_at_line_end,
            ..Self::default()
        };
        self.grow(words);
    }

    /// Puts more words after the text; the cursor stays.
    pub(crate) fn grow(&mut self, words: &[String]) {
        let known = self.text.last().map_or(0, |(_, word, _)| word + 1);
        for (word, letters) in (known..).zip(words) {
            let ends_line = (word + 1).is_multiple_of(WORDS_IN_LINE);
            let last = if self.enter_at_line_end && ends_line {
                ENTER
            } else {
                ' '
            };
            let letters = letters.chars().chain([last]).enumerate();
            self.text
                .extend(letters.map(|(position, letter)| (letter, word, position)));
        }
    }

    /// Presses and releases the letter of the cursor, or a wrong one.
    pub(crate) fn letter(&mut self, at_ms: u32, right: bool) {
        let expected = self.text[self.cursor].0;
        self.put(at_ms, if right { expected } else { WRONG });
    }

    /// Types the next lines without a mistake, a letter per `gap_ms`.
    pub(crate) fn lines(&mut self, lines: usize, gap_ms: u32) {
        let rest = self.text.iter().skip(self.cursor);
        let first_word = self.text[self.cursor].1;
        let end = first_word + lines * WORDS_IN_LINE;
        let letters: String = rest
            .take_while(|(_, word, _)| *word < end)
            .map(|(letter, ..)| letter)
            .collect();
        self.write(&letters, gap_ms);
    }

    fn put(&mut self, at_ms: u32, letter: char) {
        self.press(at_ms, &letter.to_string());
        if letter != self.text[self.cursor].0 {
            self.mistakes.push(self.cursor);
        }
        self.cursor += 1;
    }

    /// Goes on typing these letters, one per `gap_ms`; `⌫` takes the letter before back.
    pub(crate) fn write(&mut self, typed: &str, gap_ms: u32) {
        for letter in typed.chars() {
            if letter == '⌫' {
                self.backspace(self.clock_ms);
            } else {
                self.put(self.clock_ms, letter);
            }
            self.clock_ms += gap_ms;
        }
    }

    /// Lets the next letter of `write` come so much later.
    pub(crate) fn wait(&mut self, pause_ms: u32) {
        self.clock_ms += pause_ms;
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
