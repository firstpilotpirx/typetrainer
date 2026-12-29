use super::JournalLineRecord;

const LINE: &str =
    r#"{"type":"test_finished","v":1,"test":"aa","ended":"time","elapsed_ms":60000}"#;

fn read(line: &str) -> bool {
    serde_json::from_str::<JournalLineRecord>(line).is_ok()
}

#[test]
fn a_line_is_written_as_it_was_read() {
    let record: JournalLineRecord = serde_json::from_str(LINE).unwrap();

    assert_eq!(serde_json::to_string(&record).unwrap(), LINE);
}

#[test]
fn a_line_of_another_version_or_with_unknown_fields_is_not_read() {
    assert!(read(LINE));
    assert!(!read(&LINE.replace("\"v\":1", "\"v\":2")));
    assert!(!read(&LINE.replace("\"v\":1,", "")));
    assert!(!read(&LINE.replace("\"v\":1", "\"v\":1,\"more\":1")));
    assert!(!read(&LINE.replace("test_finished", "test_paused")));
}
