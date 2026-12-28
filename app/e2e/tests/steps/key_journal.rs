//! Steps of the `key-journal` capability.

use cucumber::{given, then, when};

use crate::E2eWorld;
use crate::support::typing::type_a_test;

const PLACE: &str = "typed/here";
const USUAL_PLACE: &str = ".local/share/typetrainer";

#[given("the settings name another folder for the journal")]
fn other_folder(world: &mut E2eWorld) {
    world.write_settings(&format!("journal_folder: ~/{PLACE}\n"));
    world.journal_folder = Some(world.home().join(PLACE));
}

#[when("a test is typed")]
async fn a_test_is_typed(world: &mut E2eWorld) {
    world.start_trainer().await;
    world.assert_running();
    (world.test, _) = type_a_test(world.address()).await;
}

#[then("the journal is written in that folder")]
fn journal_is_there(world: &mut E2eWorld) {
    let file = world.journal_folder.as_ref().unwrap().join("journal.jsonl");
    let journal = std::fs::read_to_string(&file).unwrap();
    for part in ["test_started", "key", "test_finished", &world.test] {
        assert!(journal.contains(part), "{part}: {journal}");
    }
    assert!(!world.home().join(USUAL_PLACE).exists());
}
