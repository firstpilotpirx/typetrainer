use jiff::Timestamp;

use super::FailedUpdateValueObject;

#[test]
fn another_reason_is_another_failure() {
    let failed = |reason: &str| FailedUpdateValueObject {
        version: "1.2.3".to_owned(),
        time: Timestamp::UNIX_EPOCH,
        reason: vec![reason.to_owned()],
    };

    assert_ne!(failed("no words"), failed("no port"));
}
