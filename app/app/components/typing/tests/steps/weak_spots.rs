use cucumber::{given, then, when};
use serde_json::json;

use super::typed_text::{
    GAP_MS, Part, SECONDS, finish_on, finish_text, names, open_trainer, report_of_all,
    report_of_this, show_text, spots,
};
use super::typing_test::{DAY, end_test_of, send_keys};
use super::word_list::start_trainer;
use crate::TypingWorld;

const LETTERS: &str = "acdefghijklmnopqstuvwxyz";
pub(super) const LAST_DAYS: [&str; 3] = ["2026-02-02", "2026-02-03", "2026-02-04"];

#[given("the user typed \"r\" 10 times, once wrong at first and then corrected")]
async fn corrected(world: &mut TypingWorld) {
    open_trainer(world).await;
    let typed = show_text(world, 1, &[("r", "r", 9), ("r", "x⌫r", 1)]);
    world.typist.write(&typed, GAP_MS);
}

#[given("the user typed \"th\" 5 times, once with a wrong \"h\"")]
async fn wrong_in_combination(world: &mut TypingWorld) {
    open_trainer(world).await;
    let typed = show_text(world, 1, &[("the", "the", 4), ("the", "txe", 1)]);
    world.typist.write(&typed, GAP_MS);
}

#[then(expr = "the {word} {string} is right in {int} percent")]
async fn is_right_in(world: &mut TypingWorld, kind: String, name: String, percent: u64) {
    let report = report_of_all(world).await;
    let list = &report[format!("{kind}s")];
    assert!(
        spots(list).contains(&(name.as_str(), percent * 1_000)),
        "{list}"
    );
}

#[given("the user closed the page during a test with mistakes")]
async fn closed_page(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("r", "r", 20), ("r", "x", 2)]).await;
    world.first_test.1 = report_of_all(world).await;
    let typed = show_text(world, 2, &[("r", "x", 20)]);
    world.typist.write(&typed, GAP_MS);
    send_keys(world).await;
}

#[when("the weak spots are counted")]
#[when("its report is shown for all tests")]
#[when("the report for all tests is shown")]
#[when("the weak letters are shown")]
#[when("the report is shown")]
async fn show_all(world: &mut TypingWorld) {
    world.results = report_of_all(world).await;
}

#[then("that test changes nothing")]
fn unchanged(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["letters"]), ["r"]);
    assert_eq!(world.results, world.first_test.1);
}

#[given("the text holds \"their\"")]
async fn holds_their(world: &mut TypingWorld) {
    open_trainer(world).await;
    show_text(world, 1, &[("their", "", 1)]);
}

#[when("the user leaves out \"h\" and types on until the end of the word")]
async fn leaves_out(world: &mut TypingWorld) {
    world.typist.write("teir ", GAP_MS);
    end_test_of(world, SECONDS, DAY).await;
}

#[then("only \"h\" counts as a mistake")]
async fn only_h(world: &mut TypingWorld) {
    let report = report_of_this(world).await;
    assert_eq!(names(&report["letters"]), ["h"]);
    assert_eq!(
        report["mixed_up"],
        json!([{ "expected": "h", "typed": "e", "times": 1 }])
    );
}

#[given("the user typed \"b\" 300 milliseconds after the letter before it, each time but one")]
async fn even_b(world: &mut TypingWorld) {
    open_trainer(world).await;
    let typed = show_text(
        world,
        1,
        &[("ab", "ab", 10), ("ab", "ax", 1), ("ab", "a", 1)],
    );
    world.typist.write(&typed, 300);
}

#[when("that one time the user waited 5 seconds")]
async fn waited(world: &mut TypingWorld) {
    world.typist.wait(4_700);
    world.typist.write("b", 300);
    end_test_of(world, SECONDS, DAY).await;
}

#[then("the time of \"b\" is 300 milliseconds")]
async fn time_of_b(world: &mut TypingWorld) {
    let report = report_of_all(world).await;
    let b = &report["letters"]["spots"][0];
    assert_eq!((&b["name"], &b["delay_ms"]), (&json!("b"), &json!(300)));
}

#[given("the user has typed one short test")]
#[given("no letter has enough samples")]
async fn short_test(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("the", "txe", 1)]).await;
}

#[then("a kind without enough samples says that more tests are needed")]
fn too_few(world: &mut TypingWorld) {
    for kind in ["letters", "combinations", "words", "symbols"] {
        let too_few = json!({ "state": "too_few", "spots": [] });
        assert_eq!(world.results[kind], too_few, "{kind}");
    }
}

#[given(
    "\"r\" is right in 80 percent, \"b\" in 90 percent and every other letter in 99 percent of many samples"
)]
async fn many_samples(world: &mut TypingWorld) {
    open_trainer(world).await;
    let letters: Vec<String> = LETTERS.chars().map(String::from).collect();
    for (half, number) in letters.chunks(LETTERS.len() / 2).zip(1..) {
        let parts: Vec<Part<'_>> = half
            .iter()
            .flat_map(|letter| [(letter.as_str(), letter.as_str(), 99), (letter, "#", 1)])
            .collect();
        finish_text(world, number, &parts).await;
    }
    let weak = [
        ("b", "b", 90),
        ("b", "#", 10),
        ("r", "r", 80),
        ("r", "#", 20),
    ];
    finish_text(world, 3, &weak).await;
}

#[then("the weak letters are \"r\" and \"b\", in that order")]
fn r_and_b(world: &mut TypingWorld) {
    assert_eq!(
        spots(&world.results["letters"]),
        [("r", 80_000), ("b", 90_000)]
    );
}

#[given(
    "\"n\" was right in 99 percent of many samples, and in half of its samples of the last 3 days"
)]
async fn new_mistakes(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("n", "n", 990), ("n", "x", 10)]).await;
    for (day, number) in LAST_DAYS.into_iter().zip(2..) {
        finish_on(world, number, day, GAP_MS, &[("n", "n", 2), ("n", "x", 2)]).await;
    }
}

#[then("\"n\" is among the weak letters with the share of the last 3 days")]
fn n_is_weak(world: &mut TypingWorld) {
    assert_eq!(spots(&world.results["letters"]), [("n", 50_000)]);
}

#[given("the user types \"p\" right but takes twice the average time for it")]
async fn slow_p(world: &mut TypingWorld) {
    open_trainer(world).await;
    let even = [("ab", "ab", 10), ("ac", "ac", 10), ("ad", "ad", 10)];
    finish_on(world, 1, DAY, 100, &even).await;
    finish_on(world, 2, DAY, 300, &[("ap", "ap", 10)]).await;
    finish_text(world, 3, &[("e", "e", 8), ("e", "x", 2)]).await;
}

#[then("\"p\" stands after the letters that are weak by mistakes")]
fn p_is_last(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["letters"]), ["e", "p"]);
}

#[given("\"r\" was weak, and on the last 3 days the user typed it many times without a mistake")]
async fn learned_r(world: &mut TypingWorld) {
    open_trainer(world).await;
    let mut parts = Vec::new();
    for (letter, wrong) in [("r", 10), ("b", 8), ("c", 6), ("d", 4)] {
        parts.extend([(letter, letter, 20 - wrong), (letter, "x", wrong)]);
    }
    finish_text(world, 1, &parts).await;
    let before = report_of_all(world).await;
    assert_eq!(names(&before["letters"]), ["r", "b", "c"]);
    for (day, number) in LAST_DAYS.into_iter().zip(2..) {
        finish_on(world, number, day, GAP_MS, &[("r", "r", 20)]).await;
    }
}

#[then("\"r\" is not among them and the next weak letter takes its place")]
fn next_takes_its_place(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["letters"]), ["b", "c", "d"]);
}

#[given("the report for all tests is shown after a second test")]
async fn second_test(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("b", "x", 20)]).await;
    finish_text(world, 2, &[("Their", "Rheir", 1), ("the", "the", 1)]).await;
    let all = report_of_all(world).await;
    assert_eq!(names(&all["letters"]), ["b"]);
}

#[when("the user switches to this test")]
async fn switches(world: &mut TypingWorld) {
    world.results = report_of_this(world).await;
}

#[then("only what was mistyped in this test is listed")]
fn only_this_test(world: &mut TypingWorld) {
    let report = &world.results;
    assert_eq!(names(&report["letters"]), ["t"]);
    assert_eq!(names(&report["combinations"]), ["th"]);
    assert_eq!(names(&report["words"]), ["their"]);
    assert_eq!(report["symbols"], json!({ "state": "none", "spots": [] }));
    let pair = json!([{ "expected": "T", "typed": "R", "times": 1 }]);
    assert_eq!(report["mixed_up"], pair);
}

#[given("\"th\" and \"the\" are weak and \"th\" is worse")]
async fn overlapping(world: &mut TypingWorld) {
    world.list = ["the", "thy"].map(str::to_owned).to_vec();
    open_trainer(world).await;
    finish_text(
        world,
        1,
        &[("the", "the", 8), ("the", "txe", 2), ("thy", "txy", 4)],
    )
    .await;
}

#[then("\"th\" is listed and \"the\" is not")]
fn no_double(world: &mut TypingWorld) {
    let combinations = names(&world.results["combinations"]);
    assert_eq!(combinations.first(), Some(&"th"));
    assert!(!combinations.contains(&"the"), "{combinations:?}");
}

#[given("the user typed \"i\" for \"e\" 6 times and \"s\" for \"r\" 4 times")]
async fn mixes_up(world: &mut TypingWorld) {
    open_trainer(world).await;
    finish_text(world, 1, &[("r", "s", 4), ("e", "i", 6), ("a", "q", 1)]).await;
}

#[then("it shows \"e\" typed as \"i\" 6 times, then \"r\" typed as \"s\" 4 times")]
fn shows_pairs(world: &mut TypingWorld) {
    let pairs = json!([
        { "expected": "e", "typed": "i", "times": 6 },
        { "expected": "r", "typed": "s", "times": 4 },
    ]);
    assert_eq!(world.results["mixed_up"], pairs);
}

#[given("a finished test with its report shown")]
async fn report_shown(world: &mut TypingWorld) {
    start_trainer(world).await;
    finish_text(world, 1, &[("their", "their", 8), ("their", "thrir", 4)]).await;
    world.first_test = (world.id.clone(), report_of_all(world).await);
    world.results = report_of_this(world).await;
}

#[when("the trainer is started again and the report is asked for")]
async fn asked_again(world: &mut TypingWorld) {
    start_trainer(world).await;
}

#[then("it is the same, for all tests and for this test")]
async fn same_report(world: &mut TypingWorld) {
    assert_eq!(names(&world.results["letters"]), ["e"]);
    assert_eq!(names(&world.first_test.1["words"]), ["their"]);
    assert_eq!(report_of_all(world).await, world.first_test.1);
    assert_eq!(report_of_this(world).await, world.results);
}
