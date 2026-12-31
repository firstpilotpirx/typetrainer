use super::AddLineRequest;

#[test]
fn only_a_count_is_read() {
    let read = |body| serde_json::from_str::<AddLineRequest>(body).ok();

    assert_eq!(read(r#"{"have":3}"#).unwrap().have, 3);
    assert!(read(r#"{"have":-1}"#).is_none());
    assert!(read(r#"{"have":3,"step":"keys"}"#).is_none());
}
