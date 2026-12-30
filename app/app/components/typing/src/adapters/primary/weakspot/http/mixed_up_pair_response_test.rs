use serde_json::json;

use super::{MixedUpPairResponse, MixedUpPairValueObject};

#[test]
fn a_pair_is_told_as_it_was_typed() {
    let pair = MixedUpPairValueObject {
        expected: 'n',
        typed: ' ',
        times: 4,
    };

    assert_eq!(
        serde_json::to_value(MixedUpPairResponse::from(&pair)).unwrap(),
        json!({ "expected": "n", "typed": " ", "times": 4 })
    );
}
