use serde_json::json;

use super::FinishTestRequest;
use crate::core::domain::test_end_enum::TestEndEnum;
use crate::core::domain::test_ending_value_object::TestEndingValueObject;

#[test]
fn both_ends_are_known() {
    for (name, ended) in [
        ("time", TestEndEnum::Time),
        ("stopped", TestEndEnum::Stopped),
    ] {
        let body = json!({ "ended": name, "elapsed_ms": 12_500 });
        let request: FinishTestRequest = serde_json::from_value(body).unwrap();

        let expected = TestEndingValueObject {
            ended,
            elapsed_ms: 12_500,
        };
        assert_eq!(TestEndingValueObject::from(request), expected);
    }
}
