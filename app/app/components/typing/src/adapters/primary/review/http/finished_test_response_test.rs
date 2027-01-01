use serde::Serialize;
use serde_json::json;
use utoipa::{PartialSchema as _, ToSchema};

use super::{accuracy, record_of_a_finished_test};

record_of_a_finished_test! {
    /// A record with a field of its own on either side.
    #[derive(Debug, Clone, PartialEq, Serialize, ToSchema)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct Framed { pub(crate) first: u32, } { pub(crate) last: u32, }
}

#[test]
fn the_fields_of_the_test_stand_between_the_own_ones() {
    let schema = serde_json::to_value(Framed::schema()).unwrap();

    let order = [
        "first",
        "started_at",
        "seconds",
        "speed",
        "accuracy",
        "last",
    ];
    assert_eq!(schema["required"], json!(order));
    let share = &schema["properties"]["accuracy"];
    assert_eq!(
        (&share["minimum"], &share["maximum"]),
        (&json!(0), &json!(100))
    );
}
