//! The practice a scenario is about.

use std::str::FromStr;

use serde_json::{Value, json};

use super::ladder_run::LadderRun;

/// How the name of practice by the user's mistakes ends.
const BY_MISTAKES: &str = " by mistakes";
const MISTAKES: &str = "mistakes";

/// A choice of practice by its name in the scenarios.
#[derive(Debug, Clone, Copy)]
pub(crate) struct NamedChoice {
    what: &'static str,
    group: &'static str,
    chosen: &'static [&'static str],
    by_mistakes: bool,
}

impl FromStr for NamedChoice {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        let group = name.strip_suffix(BY_MISTAKES);
        let (what, group_id, chosen): (_, _, &[&str]) = match group.unwrap_or(name) {
            "words" => ("words", "all", &[]),
            "long words" => ("words", "long", &[]),
            "combinations of 2 letters" => ("combinations", "2", &[]),
            "combinations of 3 letters" => ("combinations", "3", &[]),
            "combinations of 4 letters" => ("combinations", "4", &[]),
            "numbers" => ("numbers", "all", &[]),
            "numbers of the left hand" => ("numbers", "left-hand", &[]),
            "symbols" => ("symbols", "all", &[]),
            "brackets" => ("symbols", "brackets", &[]),
            "letters" => ("letters", "all", &[]),
            "the home row" => ("letters", "home-row", &[]),
            "the left hand" => ("letters", "left-hand", &[]),
            "the bottom row" => ("letters", "bottom-row", &[]),
            "the letters \"r\" and \"b\"" => ("letters", "all", &["r", "b"]),
            other => return Err(format!("no practice is named {other}")),
        };
        Ok(Self {
            what,
            group: group_id,
            chosen,
            by_mistakes: group.is_some(),
        })
    }
}

impl NamedChoice {
    /// The same by the user's mistakes.
    pub(crate) fn by_mistakes(self) -> Self {
        Self {
            by_mistakes: true,
            ..self
        }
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
    /// The mistakes of every group the trainer shows.
    pub(crate) mistakes: Value,
    /// What the trainer picked for the practice that is shown.
    pub(crate) trained: Vec<String>,
    /// The layout the user picked, as the page names it; nothing before any choice.
    pub(crate) layout: Option<String>,
    /// The practice of mistakes by steps.
    pub(crate) ladder: LadderRun,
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
        if named.by_mistakes {
            self.choice["by"] = json!(MISTAKES);
        }
    }

    pub(crate) fn is_by_mistakes(&self) -> bool {
        self.choice["by"] == MISTAKES
    }

    /// The practice that is shown, as the page tells it with the first keys.
    pub(crate) fn shown(&self) -> Value {
        let mut shown = self.choice.clone();
        if !self.trained.is_empty() {
            shown["chosen"] = json!(self.trained);
        }
        shown
    }

    /// The chosen group as the trainer shows it.
    pub(crate) fn group(&self) -> &Value {
        self.chosen_of(&self.groups)
    }

    /// The mistakes of the chosen group.
    pub(crate) fn mistakes(&self) -> &Value {
        &self.chosen_of(&self.mistakes)["mistakes"]
    }

    fn chosen_of<'a>(&self, offered: &'a Value) -> &'a Value {
        let what = self.choice["what"].as_str().unwrap();
        let mut groups = offered[what].as_array().unwrap().iter();
        groups
            .find(|group| group["id"] == self.choice["group"])
            .unwrap()
    }

    /// The items of the chosen group.
    pub(crate) fn items(&self) -> Vec<String> {
        serde_json::from_value(self.group()["items"].clone()).unwrap()
    }
}
