//! For which layout the page asks for the courses.

use serde::Deserialize;
use utoipa::IntoParams;

use crate::adapters::primary::pagesettings::http::change_page_settings_request::LayoutRequest;

/// The choice in the address of the call.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShowLessonsRequest {
    /// The layout the letters are taught by; QWERTY when it is left out.
    #[param(nullable = false)]
    pub(crate) layout: Option<LayoutRequest>,
}

#[cfg(test)]
#[path = "show_lessons_request_test.rs"]
mod show_lessons_request_test;
