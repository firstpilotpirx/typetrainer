//! Finds the place of a fault in the text of the settings file.

use crate::core::domain::source_place_value_object::SourcePlaceValueObject;

/// Points into the text of a settings file.
#[derive(Debug, Clone, Copy)]
pub(super) struct SettingsTextToPlaceMapper<'a> {
    text: &'a str,
}

/// A line that sets something: its number, its text and the bytes of the name and of the value.
struct SettingLine<'a> {
    number: usize,
    code: &'a str,
    name: (usize, usize),
    value: (usize, usize),
}

impl<'a> SettingsTextToPlaceMapper<'a> {
    pub(super) const fn new(text: &'a str) -> Self {
        Self { text }
    }

    /// The name of a setting; the first line when no line starts with it.
    pub(super) fn name(self, name: &str) -> SourcePlaceValueObject {
        self.line_of(name)
            .map_or_else(|| self.first_line(), |found| found.place(found.name))
    }

    /// The value of a setting; its name when the value is on other lines.
    pub(super) fn value(self, name: &str) -> SourcePlaceValueObject {
        let Some(found) = self.line_of(name) else {
            return self.first_line();
        };
        let (start, end) = found.value;
        found.place(if start == end {
            found.name
        } else {
            found.value
        })
    }

    /// One character; the end of the last line when the position is after the text.
    pub(super) fn position(self, line: usize, column: usize) -> SourcePlaceValueObject {
        let last = self.text.lines().count().max(1);
        let number = line.min(last);
        let code = self.text.lines().nth(number - 1).unwrap_or_default();
        let end = code.chars().count() + 1;
        SourcePlaceValueObject {
            line: number,
            column: if line > last { end } else { column.min(end) },
            length: 1,
            code: code.to_owned(),
        }
    }

    /// The first line that holds more than a comment.
    pub(super) fn first_line(self) -> SourcePlaceValueObject {
        let (number, code) = (1..)
            .zip(self.text.lines())
            .find(|(_, line)| !line.trim().is_empty() && !line.trim_start().starts_with('#'))
            .unwrap_or((1, ""));
        SourcePlaceValueObject {
            line: number,
            column: 1,
            length: code.chars().count().max(1),
            code: code.to_owned(),
        }
    }

    fn line_of(self, name: &str) -> Option<SettingLine<'a>> {
        (1..)
            .zip(self.text.lines())
            .find_map(|(number, code)| SettingLine::read(number, code, name))
    }
}

impl<'a> SettingLine<'a> {
    fn read(number: usize, code: &'a str, name: &str) -> Option<Self> {
        let quotes = ['"', '\''];
        let start = code.len() - code.trim_start().trim_start_matches(quotes).len();
        let after = code[start..].strip_prefix(name)?;
        let rest = after
            .trim_start_matches(quotes)
            .trim_start()
            .strip_prefix(':')?;
        if !rest.is_empty() && !rest.starts_with(char::is_whitespace) {
            return None;
        }
        let bare = rest.find(" #").map_or(rest, |comment| &rest[..comment]);
        let value_start = code.len() - rest.trim_start().len();
        let value_end = value_start + bare.trim().len();
        Some(Self {
            number,
            code,
            name: (start, start + name.len()),
            value: (value_start.min(value_end), value_end),
        })
    }

    fn place(&self, (start, end): (usize, usize)) -> SourcePlaceValueObject {
        SourcePlaceValueObject {
            line: self.number,
            column: self.code[..start].chars().count() + 1,
            length: self.code[start..end].chars().count(),
            code: self.code.to_owned(),
        }
    }
}

#[cfg(test)]
#[path = "settings_text_to_place_mapper_test.rs"]
mod settings_text_to_place_mapper_test;
