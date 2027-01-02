use super::PermanentRunError;

#[test]
fn says_what_stands_in_the_way() {
    let text = |error: PermanentRunError| error.to_string();

    assert_eq!(
        text(PermanentRunError::NeedsMacos),
        "the permanent run needs macOS"
    );
    assert_eq!(
        text(PermanentRunError::PortTaken { port: 4747 }),
        "port 4747 is used by another program"
    );
    assert_eq!(text(PermanentRunError::Refused("no".to_owned())), "no");
}
