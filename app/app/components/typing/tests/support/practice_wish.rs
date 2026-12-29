//! The practice a scenario is about.

use std::str::FromStr;

use serde_json::{Value, json};

/// A choice of practice by its name in the scenarios.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamedChoice {
    what: &'static str,
    group: &'static str,
    chosen: &'static [&'static str],
}

impl FromStr for NamedChoice {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let (what, group, chosen): (_, _, &[&str]) = match name {
            "words" => ("words", "all", &[]),
            "long words" => ("words", "long", &[]),
            "combinations of 3 letters" => ("combinations", "3", &[]),
            "combinations of 4 letters" => ("combinations", "4", &[]),
            "numbers" => ("numbers", "all", &[]),
            "numbers of the left hand" => ("numbers", "left-hand", &[]),
            "symbols" => ("symbols", "all", &[]),
            "brackets" => ("symbols", "brackets", &[]),
            "the left hand" => ("letters", "left-hand", &[]),
            "the bottom row" => ("letters", "bottom-row", &[]),
            "the letters \"r\" and \"b\"" => ("letters", "all", &["r", "b"]),
            other => return Err(format!("no practice is named {other}")),
        };
        Ok(Self {
            what,
            group,
            chosen,
        })
    }
}

/// What the user chose and what the trainer offers.
#[derive(Debug, Default)]
pub(crate) struct PracticeWish {
    /// The choice as the page sends it; nothing for a normal test.
    pub(crate) choice: Value,
    /// The switch for capital letters.
    pub(crate) capitals: bool,
    /// The groups the trainer shows.
    pub(crate) groups: Value,
}

impl PracticeWish {
    /// Takes the choice, with capital letters when their switch is on.
    pub(crate) fn choose(&mut self, named: NamedChoice) {
        self.choice = json!({
            "what": named.what,
            "group": named.group,
            "chosen": named.chosen,
            "capitals": self.capitals,
        });
    }

    /// The chosen group as the trainer shows it.
    pub(crate) fn group(&self) -> &Value {
        let what = self.choice["what"].as_str().unwrap();
        let mut groups = self.groups[what].as_array().unwrap().iter();
        groups
            .find(|group| group["id"] == self.choice["group"])
            .unwrap()
    }

    /// The items of the chosen group.
    pub(crate) fn items(&self) -> Vec<String> {
        serde_json::from_value(self.group()["items"].clone()).unwrap()
    }
}
