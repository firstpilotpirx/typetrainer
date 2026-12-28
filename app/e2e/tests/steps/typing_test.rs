//! Steps of the `typing-test` capability.

use cucumber::{given, then, when};

use crate::E2eWorld;
use crate::support::typing::{results, type_a_test};

#[given("a finished test with its results shown")]
async fn finished_test(world: &mut E2eWorld) {
    world.start_trainer().await;
    world.assert_running();
    let (test, shown) = type_a_test(world.address()).await;
    world.test = test;
    world.results.push(shown);
}

#[when("the trainer is started again and the results of that test are asked for")]
async fn asked_again(world: &mut E2eWorld) {
    world.last_start().interrupt().await;
    world.start_trainer().await;
    world.assert_running();
    let again = results(world.address(), &world.test).await;
    world.results.push(again);
}

#[then("the results are the same")]
fn same_results(world: &mut E2eWorld) {
    let [shown, again] = world.results.as_slice() else {
        panic!("not two results: {:?}", world.results);
    };
    assert!(shown["speed"].as_f64().unwrap() > 0.0, "{shown}");
    assert_eq!(shown, again);
}
