//! The courses and what is passed in them.

use cucumber::{given, then, when};
use serde_json::{Value, json};

use super::ladder_typing::{
    LESSONS, Typed, begin_ladder, begin_lesson, end_ladder, kind_of, lesson_of, mix_of,
    named_spots, reach, type_line,
};
use crate::TypingWorld;
use crate::steps::practice::OFFERED;
use crate::steps::typed_text::{finish_text, open_trainer, read};
use crate::steps::word_list::{built_in, start_trainer};

const COMBINATION_SIZES: [&str; 4] = ["2", "3", "4", "5"];

pub(super) async fn course(world: &TypingWorld, what: &str) -> Value {
    let layout = world.practice.layout.as_ref();
    let query = layout.map_or_else(String::new, |layout| format!("?layout={layout}"));
    let answer = read(world, &format!("{LESSONS}{query}")).await;
    let courses = answer["courses"].as_array().unwrap();
    let order: Vec<&Value> = courses.iter().map(|course| &course["what"]).collect();
    assert_eq!(
        order,
        ["letters", "combinations", "words", "numbers", "symbols"]
    );
    let mut courses = courses.iter();
    courses
        .find(|course| course["what"] == what)
        .unwrap()
        .clone()
}

/// The lessons of the opened course in the order shown.
fn lessons(course: &Value) -> Vec<Value> {
    let parts = course["parts"].as_array().unwrap().iter();
    parts
        .flat_map(|part| part["lessons"].as_array().unwrap().clone())
        .collect()
}

pub(super) fn lesson(course: &Value, name: impl Into<Value>) -> Option<Value> {
    let name = name.into();
    let mut lessons = lessons(course).into_iter();
    lessons.find(|lesson| lesson["name"] == name)
}

/// A passed lesson can be one to repeat as well.
fn is_passed(lesson: &Value) -> bool {
    lesson["state"] == "passed" || lesson["state"] == "repeat"
}

/// Types the lesson that is shown without a mistake until it is over.
async fn type_to_the_end(world: &mut TypingWorld) {
    while !world.practice.ladder.over {
        type_line(world, Typed::Perfectly).await;
    }
    end_ladder(world).await;
}

pub(super) async fn pass(world: &mut TypingWorld, wish: &Value) {
    begin_lesson(world, wish).await;
    type_to_the_end(world).await;
}

#[given(expr = "the user passed the lessons of {string} and {string}")]
async fn passed_two(world: &mut TypingWorld, first: String, second: String) {
    for name in [first, second] {
        pass(world, &lesson_of(&[name.as_str()])).await;
    }
}

#[given(expr = "the user passed the lesson of {string}")]
async fn passed_one(world: &mut TypingWorld, name: String) {
    pass(world, &lesson_of(&[name.as_str()])).await;
}

#[given(expr = "the user passed the lesson of {string} with a journal in a folder")]
pub(super) async fn passed_in_a_folder(world: &mut TypingWorld, name: String) {
    start_trainer(world).await;
    pass(world, &lesson_of(&[name.as_str()])).await;
}

#[given("the user's own word list holds no word with \"q\"")]
fn no_word_with_q(world: &mut TypingWorld) {
    world.list = built_in();
    world.list.retain(|word| !word.contains('q'));
}

#[given("\"b\" passed all steps in Repeat")]
async fn passed_in_repeat(world: &mut TypingWorld) {
    open_trainer(world).await;
    begin_ladder(world, named_spots(&["b"])).await;
    reach(world, "b", "mixed").await;
    type_line(world, Typed::Well).await;
    end_ladder(world).await;
}

#[given(expr = "the user stopped the lesson of {string} at the step {string} and never passed it")]
async fn stopped_at(world: &mut TypingWorld, name: String, reached: String) {
    begin_lesson(world, &lesson_of(&[name.as_str()])).await;
    reach(world, name.as_str(), reached.as_str()).await;
    end_ladder(world).await;
}

#[given("the lesson of \"d\" is passed and \"d\" is weak by mistakes now")]
async fn d_goes_wrong(world: &mut TypingWorld) {
    pass(world, &lesson_of(&["d"])).await;
    finish_text(world, 1, &[("d", "d", 10), ("d", "x", 10)]).await;
}

#[given("every lesson of numbers is passed and \"7\" is to be repeated")]
async fn all_numbers(world: &mut TypingWorld) {
    let digits: Vec<String> = (0..10).map(|digit| digit.to_string()).collect();
    let digits: Vec<&str> = digits.iter().map(String::as_str).collect();
    pass(world, &lesson_of(&digits)).await;
    for hand in ["left-hand", "right-hand", "all"] {
        pass(world, &mix_of("numbers", hand)).await;
    }
    finish_text(world, 1, &[("7", "x", 40)]).await;
}

#[when(expr = "the user opens the course of {word}")]
async fn opens_course(world: &mut TypingWorld, what: String) {
    open_trainer(world).await;
    world.results = course(world, &what).await;
}

#[when("the user types it again and stops at \"keys\"")]
async fn again_badly(world: &mut TypingWorld) {
    begin_lesson(world, &lesson_of(&["b"])).await;
    type_line(world, Typed::Badly).await;
    end_ladder(world).await;
    assert_eq!(world.results["trained"][0]["step"], "keys");
}

#[then("the parts are the home row, the top row, the bottom row and all rows together")]
fn parts_of_letters(world: &mut TypingWorld) {
    let parts = world.results["parts"].as_array().unwrap().iter();
    let ids: Vec<&Value> = parts.map(|part| &part["id"]).collect();
    assert_eq!(ids, ["home-row", "top-row", "bottom-row", "together"]);
}

#[then("each of the 26 letters has one lesson")]
fn every_letter(world: &mut TypingWorld) {
    let mut letters = lessons(&world.results);
    letters.retain(|lesson| lesson["mix"] == json!(false));
    let mut names: Vec<&str> = letters
        .iter()
        .map(|lesson| lesson["name"].as_str().unwrap())
        .collect();
    names.sort_unstable();
    let alphabet: Vec<String> = ('a'..='z').map(String::from).collect();
    assert_eq!(names, alphabet);
    assert!(letters.iter().all(|lesson| lesson["state"] == "new"));
}

/// The groups of practice hold the most frequent combinations.
#[then("the 48 most frequent combinations of 2, of 3, of 4 and of 5 letters have a lesson each")]
async fn frequent_combinations(world: &mut TypingWorld) {
    let practice = read(world, "/api/practice").await;
    let parts = world.results["parts"].as_array().unwrap();
    assert_eq!(parts.len(), COMBINATION_SIZES.len());
    for ((part, group), size) in parts
        .iter()
        .zip(practice["combinations"].as_array().unwrap())
        .zip(COMBINATION_SIZES)
    {
        let mut items = part["lessons"].as_array().unwrap().clone();
        items.retain(|lesson| lesson["mix"] == json!(false));
        let names: Value = items.iter().map(|lesson| lesson["name"].clone()).collect();
        assert_eq!((&part["id"], &group["id"]), (&json!(size), &json!(size)));
        assert_eq!(names, group["items"]);
        assert_eq!(items.len(), OFFERED);
    }
}

#[then(expr = "the course shows {int} passed lessons of {int}")]
fn counted(world: &mut TypingWorld, passed: usize, total: usize) {
    let course = &world.results;
    assert_eq!(
        (&course["passed"], &course["total"]),
        (&json!(passed), &json!(total))
    );
    let lessons = lessons(course);
    assert_eq!(lessons.len(), total);
    assert_eq!(lessons.iter().filter(|one| is_passed(one)).count(), passed);
}

#[then(expr = "there is no lesson of {string}")]
fn no_lesson(world: &mut TypingWorld, name: String) {
    assert_ne!(lessons(&world.results), Vec::<Value>::new());
    assert_eq!(lesson(&world.results, name), None);
}

pub(super) async fn letter(world: &TypingWorld, name: &str) -> Value {
    lesson(&course(world, "letters").await, name).unwrap()
}

#[then(expr = "the lesson of {string} is passed")]
async fn is_now_passed(world: &mut TypingWorld, name: String) {
    let course = course(world, kind_of(&name)).await;
    let lesson = lesson(&course, name).unwrap();
    assert!(is_passed(&lesson), "{lesson}");
}

#[then(expr = "the lesson of {string} is not passed")]
async fn is_not_passed(world: &mut TypingWorld, name: String) {
    assert_eq!(letter(world, &name).await["state"], "begun");
}

#[then("the mix is over and passed")]
async fn mix_passed(world: &mut TypingWorld) {
    assert!(world.practice.ladder.over);
    end_ladder(world).await;
    let mix = letter(world, "home-row").await;
    assert_eq!(
        mix,
        json!({ "name": "home-row", "mix": true, "state": "passed" })
    );
}

#[then("the lessons of the single letters stay new")]
async fn letters_stay_new(world: &mut TypingWorld) {
    let course = course(world, "letters").await;
    assert_eq!(course["passed"], json!(1));
    for name in "asdfghjkl".chars().map(String::from) {
        assert_eq!(
            lesson(&course, name.as_str()).unwrap()["state"],
            "new",
            "{name}"
        );
    }
}

#[then(expr = "the lesson of {string} shows the step {string}")]
fn shows_step(world: &mut TypingWorld, name: String, reached: String) {
    let begun =
        json!({ "name": name, "mix": false, "state": "begun", "step": Value::from(reached) });
    assert_eq!(lesson(&world.results, name), Some(begun));
}

#[then(expr = "the lesson of {string} is marked to repeat")]
fn to_repeat(world: &mut TypingWorld, name: String) {
    let repeat = json!({ "name": name, "mix": false, "state": "repeat" });
    assert_eq!(lesson(&world.results, name), Some(repeat));
}

#[then("the third lesson is offered as the next one")]
fn third_is_next(world: &mut TypingWorld) {
    assert_eq!(world.results["next"], lessons(&world.results)[2]);
}

#[then(expr = "the lesson of {string} is offered")]
fn is_offered(world: &mut TypingWorld, name: String) {
    let course = &world.results;
    assert_eq!(course["passed"], course["total"]);
    assert_eq!(course["next"]["name"], Value::from(name));
}
