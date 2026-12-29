use super::{PageLinkValueObject, SCHEME};

#[test]
fn holds_the_address_and_the_port() {
    let link = PageLinkValueObject::of("computer", 4747).to_string();

    assert_eq!(link, format!("{SCHEME}://computer:4747"));
}
