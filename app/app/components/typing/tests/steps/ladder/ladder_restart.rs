//! Practice in a trainer that stops.

use cucumber::{given, then, when};
use serde_json::json;

use super::ladder_typing::{
    Typed, begin_ladder, get_line, send_ladder_keys, turns, type_letters, type_line,
};
use super::weak_typing::mistype_nine;
use crate::TypingWorld;
use crate::steps::word_list::start_trainer;

#[given("the user types in practice of six mistakes, and the last three had no line yet")]
async fn in_six_mistakes(world: &mut TypingWorld) {
    start_trainer(world).await;
    mistype_nine(world).await;
    begin_ladder(world, json!({ "of": "all" })).await;
    let order = ["k", "ob", "river", "w", "gh", "table"];
    assert_eq!(world.practice.ladder.names(), order);
    type_letters(world, Typed::Well);
    send_ladder_keys(world).await;
}

#[when("the trainer stops and starts again during practice")]
async fn restarts(world: &mut TypingWorld) {
    start_trainer(world).await;
    get_line(world).await;
}

#[then("the next lines are of these three, and later ones follow from the lines typed before")]
async fn goes_on(world: &mut TypingWorld) {
    for _ in 0..3 {
        type_line(world, Typed::Well).await;
    }
    let order = ["k", "ob", "river", "w", "gh", "table", "k"];
    assert_eq!(turns(world, 0), order);
    assert_eq!(world.practice.ladder.last_line(), ("k", "combinations"));
}
