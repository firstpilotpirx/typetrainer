//! Where the files of the page come from.

use std::borrow::Cow;

/// The bytes of a file of the page, by its path such as `index.html`.
pub type PageSource = fn(&str) -> Option<Cow<'static, [u8]>>;

#[cfg(test)]
#[path = "page_source_test.rs"]
mod page_source_test;
