//! What kind of file the browser gets.

use std::path::Path;

const UNKNOWN: &str = "application/octet-stream";
const TYPES: [(&str, &str); 9] = [
    ("html", "text/html; charset=utf-8"),
    ("js", "text/javascript; charset=utf-8"),
    ("css", "text/css; charset=utf-8"),
    ("json", "application/json"),
    ("txt", "text/plain; charset=utf-8"),
    ("woff2", "font/woff2"),
    ("svg", "image/svg+xml"),
    ("png", "image/png"),
    ("ico", "image/x-icon"),
];

/// The content type of a file of the page, by its extension.
pub(crate) fn content_type(file: &str) -> &'static str {
    let extension = Path::new(file)
        .extension()
        .and_then(|extension| extension.to_str());
    TYPES
        .iter()
        .find(|(known, _)| Some(*known) == extension)
        .map_or(UNKNOWN, |(_, kind)| kind)
}

#[cfg(test)]
#[path = "content_type_mapper_test.rs"]
mod content_type_mapper_test;
