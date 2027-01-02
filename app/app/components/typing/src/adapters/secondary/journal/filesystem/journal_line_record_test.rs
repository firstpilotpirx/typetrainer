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

#[test]
fn a_release_is_told_apart_before_its_line_is_read() {
    let release = r#"{"type":"key","v":1,"test":"000000000000000000000000000000aa","seq":4294967295,"kind":"release","at_ms":0,"expected":"t","typed":"t","word":0,"position":0,"correction":false}"#;
    let quoting = r#"{"type":"test_started","v":1,"test":"aa","words":["\"kind\":\"release\""]}"#;

    assert!(JournalLineRecord::is_release(release.as_bytes()));
    for other in [LINE, quoting, "", &release.replace("release", "press")] {
        assert!(!JournalLineRecord::is_release(other.as_bytes()), "{other}");
    }
}
