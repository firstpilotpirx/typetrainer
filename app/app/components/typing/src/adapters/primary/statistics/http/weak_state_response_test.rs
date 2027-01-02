use serde_json::json;

use super::{WeakStateEnum, WeakStateResponse};

#[test]
fn every_state_has_its_name() {
    let states = [
        WeakStateEnum::Learned,
        WeakStateEnum::Better,
        WeakStateEnum::Worse,
        WeakStateEnum::Same,
        WeakStateEnum::New,
    ];

    let names = serde_json::to_value(states.map(WeakStateResponse::from)).unwrap();

    assert_eq!(names, json!(["learned", "better", "worse", "same", "new"]));
}
