use super::content_type;

#[test]
fn knows_the_files_of_a_page() {
    assert_eq!(content_type("index.html"), "text/html; charset=utf-8");
    assert_eq!(
        content_type("assets/a.b.js"),
        "text/javascript; charset=utf-8"
    );
    assert_eq!(content_type("assets/font.woff2"), "font/woff2");
}

#[test]
fn an_unknown_file_is_only_bytes() {
    assert_eq!(content_type("page.unknown"), "application/octet-stream");
    assert_eq!(content_type("page"), "application/octet-stream");
}
