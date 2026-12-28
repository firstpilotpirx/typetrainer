use std::borrow::Cow;

use super::PageSource;

#[test]
fn a_page_may_own_its_bytes_or_borrow_them() {
    let source: PageSource = |file| match file {
        "borrowed" => Some(Cow::Borrowed(b"a")),
        "owned" => Some(Cow::Owned(b"a".to_vec())),
        _ => None,
    };

    assert_eq!(source("borrowed"), source("owned"));
    assert_eq!(source("none"), None);
}
