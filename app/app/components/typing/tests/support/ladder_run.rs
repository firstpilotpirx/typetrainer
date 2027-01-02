//! Practice of mistakes by steps, as the page holds it.

use serde_json::{Value, json};

/// What the trainer offered and gave.
#[derive(Debug, Default)]
pub(crate) struct LadderRun {
    /// The mistakes the trainer would train.
    pub(crate) offer: Value,
    /// Which of them the user asked for.
    pub(crate) wish: Value,
    /// The picked mistakes in the order of their turns.
    pub(crate) spots: Vec<Value>,
    /// Every line so far, with those that are not typed yet.
    pub(crate) lines: Vec<Value>,
    /// What the trainer said of the lesson; nothing for practice of mistakes.
    pub(crate) lesson: Value,
    /// The layout the trainer named with the practice; nothing when it trains no letter.
    pub(crate) layout: Value,
    /// Whether the trainer said that the lesson is over.
    pub(crate) over: bool,
    /// The share of every typed line in thousandths of a percent.
    pub(crate) shares: Vec<u64>,
}

impl LadderRun {
    /// The user goes on to another text.
    pub(crate) fn leave(&mut self) {
        self.spots.clear();
        self.lines.clear();
        self.shares.clear();
        self.lesson = Value::Null;
        self.layout = Value::Null;
        self.over = false;
    }

    /// The practice as the page tells it with the first keys; nothing for another text.
    pub(crate) fn steps(&self) -> Option<Value> {
        let mut steps = json!({ "spots": self.spots, "lines": self.lines });
        if !self.lesson.is_null() {
            steps["lesson"] = self.lesson.clone();
        }
        if !self.layout.is_null() {
            steps["layout"] = self.layout.clone();
        }
        (!self.lines.is_empty()).then_some(steps)
    }

    pub(crate) fn names(&self) -> Vec<&str> {
        let names = self.spots.iter().map(|spot| spot["name"].as_str());
        names.map(Option::unwrap).collect()
    }

    /// The mistake and the step of a line.
    pub(crate) fn line(&self, at: usize) -> (&str, &str) {
        let line = &self.lines[at];
        (
            line["name"].as_str().unwrap(),
            line["step"].as_str().unwrap(),
        )
    }

    pub(crate) fn last_line(&self) -> (&str, &str) {
        self.line(self.lines.len() - 1)
    }

    /// The line the user types now.
    pub(crate) fn now(&self) -> usize {
        self.shares.len()
    }

    pub(crate) fn words(&self, at: usize) -> Vec<String> {
        serde_json::from_value(self.lines[at]["words"].clone()).unwrap()
    }

    /// The words of every typed line of a step.
    pub(crate) fn typed_of(&self, step: &str) -> Vec<Vec<String>> {
        let of_step = (0..self.now()).filter(|&at| self.line(at).1 == step);
        of_step.map(|at| self.words(at)).collect()
    }
}
