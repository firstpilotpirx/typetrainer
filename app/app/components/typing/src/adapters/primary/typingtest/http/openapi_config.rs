//! The description of the calls.

use utoipa::OpenApi;

/// Describes every call about typing tests.
#[derive(Debug, OpenApi)]
#[openapi(
    paths(
        super::show_practice_handler::show_practice,
        super::start_test_handler::start_test,
        super::start_timed_test_handler::start_timed_test,
        super::record_keys_handler::record_keys,
        super::finish_test_handler::finish_test,
        super::show_results_handler::show_results,
        crate::adapters::primary::ladder::http::show_mistake_practice_handler::show_mistake_practice,
        crate::adapters::primary::ladder::http::start_mistake_practice_handler::start_mistake_practice,
        crate::adapters::primary::ladder::http::add_line_handler::add_line,
        crate::adapters::primary::lesson::http::show_lessons_handler::show_lessons,
        crate::adapters::primary::lesson::http::start_lesson_handler::start_lesson,
        crate::adapters::primary::weakspot::http::show_mistakes_handler::show_mistakes,
        crate::adapters::primary::weakspot::http::show_weak_spots_handler::show_weak_spots,
        crate::adapters::primary::weakspot::http::show_test_weak_spots_handler::show_test_weak_spots,
        crate::adapters::primary::statistics::http::show_statistics_handler::show_statistics,
        crate::adapters::primary::statistics::http::show_spot_statistics_handler::show_spot_statistics,
        crate::adapters::primary::statistics::http::show_weak_progress_handler::show_weak_progress,
        crate::adapters::primary::statistics::http::show_weak_spot_progress_handler::show_weak_spot_progress,
        crate::adapters::primary::review::http::show_tests_handler::show_tests,
        crate::adapters::primary::review::http::show_test_review_handler::show_test_review,
        crate::adapters::primary::pagesettings::http::show_page_settings_handler::show_page_settings,
        crate::adapters::primary::pagesettings::http::change_page_settings_handler::change_page_settings,
    ),
    components(schemas(
        crate::adapters::primary::statistics::http::statistics_request::PeriodRequest,
        crate::adapters::primary::statistics::http::statistics_request::StatisticsKindRequest,
        crate::adapters::primary::statistics::http::spot_statistics_request::SpotKindRequest,
    )),
    tags(
        (name = "tests", description = "Typing tests, their keys and their results"),
        (name = "practice", description = "What can be trained"),
        (name = "lessons", description = "Courses of lessons and what is passed"),
        (name = "weak-spots", description = "What the user often mistypes"),
        (name = "statistics", description = "How the typing went over time"),
        (name = "page-settings", description = "The choices made on the page"),
    )
)]
pub(crate) struct OpenapiConfig;

#[cfg(test)]
#[path = "openapi_config_test.rs"]
mod openapi_config_test;
