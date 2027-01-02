use super::{last_lines, port};
use crate::core::domain::page_link_value_object::PageLinkValueObject;

/// What a start at this port prints.
fn start(port: u16) -> String {
    let link = PageLinkValueObject::of("own", port);
    format!("✓ typetrainer 1.2.3 is running: {link}\nPress Ctrl+C to stop\n")
}

#[test]
fn finds_the_port_of_the_last_start_that_worked() {
    let log = [&start(5000), &start(6000), "✗ port 7000 is used\n"].concat();

    assert_eq!(port(&log), Some(6000));
    assert_eq!(port("✗ no words\n"), None);
}

#[test]
fn shows_a_repeated_failure_once() {
    let again = "✗ port 4747 is used\nSet another one\n";

    assert_eq!(
        last_lines(&again.repeat(9)),
        ["✗ port 4747 is used", "Set another one"]
    );
}

#[test]
fn shows_the_last_five_lines_in_their_order() {
    assert_eq!(
        last_lines("1\n2\n3\n\n4\n5\n6\n"),
        ["2", "3", "4", "5", "6"]
    );
}
