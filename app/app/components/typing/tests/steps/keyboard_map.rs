use cucumber::{given, then};
use serde_json::{Value, json};

use super::typed_text::{GAP_MS, finish_on, finish_text, open_trainer, report_of_all, spots};
use super::weak_spots::LAST_DAYS;
use crate::TypingWorld;

/// The share of right ones the key of a letter shows.
fn share_of(report: &Value, letter: &Value) -> Option<Value> {
    let letters = report["keyboard_letters"].as_array().unwrap();
    let key = letters.iter().find(|key| key["name"] == *letter)?;
    Some(key["right"].clone())
}

#[given("the user typed \"q\" 3 times and \"r\" often")]
async fn few_and_often(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("q", "q", 3), ("r", "r", 20)]).await;
}

#[then("the keyboard has a number for \"r\" and none for \"q\"")]
fn only_often(world: &mut TypingWorld) {
    let letters = json!([{ "name": "r", "right": 100.0 }]);
    assert_eq!(world.results["keyboard_letters"], letters);
}

#[then("there is no keyboard")]
fn no_keyboard(world: &mut TypingWorld) {
    assert_eq!(world.results["keyboard_letters"], json!([]));
}

#[given("\"r\" is weak and listed with 86 percent, the share of the last 3 days")]
async fn weak_r(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("r", "r", 990), ("r", "x", 10)]).await;
    let days = [(15, 2), (14, 3), (14, 2)];
    for ((day, (right, wrong)), number) in LAST_DAYS.into_iter().zip(days).zip(2..) {
        let typed = [("r", "r", right), ("r", "x", wrong)];
        finish_on(world, number, day, GAP_MS, &typed).await;
    }
    let report = report_of_all(world).await;
    assert_eq!(spots(&report["letters"]), [("r", 86_000)]);
}

#[given("the user typed \"z\" 2 times in this test, once wrong")]
async fn half_of_z(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("z", "z", 1), ("z", "x", 1)]).await;
}

#[then(expr = "the key {string} shows {int} percent")]
fn key_shows(world: &mut TypingWorld, letter: String, percent: u32) {
    let share = share_of(&world.results, &Value::from(letter));
    assert_eq!(share, Some(json!(f64::from(percent))));
}
