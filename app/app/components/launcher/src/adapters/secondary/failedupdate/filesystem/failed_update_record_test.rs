use super::FailedUpdateRecord;
use crate::core::domain::failed_update_value_object::FailedUpdateValueObject;

const TEXT: &str = r#"{"version":"1.2.3","time":"2027-01-05T18:20:00Z","reason":["no words"]}"#;

#[test]
fn a_written_update_reads_back_the_same() {
    let record: FailedUpdateRecord = serde_json::from_str(TEXT).unwrap();
    let failed = FailedUpdateValueObject::try_from(record).unwrap();

    let written = serde_json::to_string(&FailedUpdateRecord::from(&failed)).unwrap();

    assert_eq!(failed.version, "1.2.3");
    assert_eq!(written, TEXT);
}

#[test]
fn refuses_a_time_that_is_none_and_a_field_it_does_not_know() {
    let record = FailedUpdateRecord {
        version: String::new(),
        time: "yesterday".to_owned(),
        reason: Vec::new(),
    };

    assert!(FailedUpdateValueObject::try_from(record).is_err());
    let more = TEXT.replace('{', r#"{"more":1,"#);
    assert!(serde_json::from_str::<FailedUpdateRecord>(&more).is_err());
}
