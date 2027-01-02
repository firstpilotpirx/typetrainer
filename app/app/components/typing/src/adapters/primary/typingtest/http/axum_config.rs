//! The addresses of the calls.

use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};

use super::finish_test_handler::finish_test;
use super::record_keys_handler::record_keys;
use super::show_practice_handler::show_practice;
use super::show_results_handler::show_results;
use super::start_test_handler::start_test;
use super::start_timed_test_handler::start_timed_test;
use crate::adapters::primary::ladder::http::add_line_handler::add_line;
use crate::adapters::primary::ladder::http::show_mistake_practice_handler::show_mistake_practice;
use crate::adapters::primary::ladder::http::start_mistake_practice_handler::start_mistake_practice;
use crate::adapters::primary::lesson::http::show_lessons_handler::show_lessons;
use crate::adapters::primary::lesson::http::start_lesson_handler::start_lesson;
use crate::adapters::primary::pagesettings::http::change_page_settings_handler::change_page_settings;
use crate::adapters::primary::pagesettings::http::show_page_settings_handler::show_page_settings;
use crate::adapters::primary::review::http::show_test_review_handler::show_test_review;
use crate::adapters::primary::review::http::show_tests_handler::show_tests;
use crate::adapters::primary::statistics::http::show_spot_statistics_handler::show_spot_statistics;
use crate::adapters::primary::statistics::http::show_statistics_handler::show_statistics;
use crate::adapters::primary::statistics::http::show_weak_progress_handler::show_weak_progress;
use crate::adapters::primary::statistics::http::show_weak_spot_progress_handler::show_weak_spot_progress;
use crate::adapters::primary::weakspot::http::show_mistakes_handler::show_mistakes;
use crate::adapters::primary::weakspot::http::show_test_weak_spots_handler::show_test_weak_spots;
use crate::adapters::primary::weakspot::http::show_weak_spots_handler::show_weak_spots;
use crate::core::application::typing_use_cases::TypingUseCases;

/// Every call about typing tests.
pub(crate) fn routes(cases: Arc<TypingUseCases>) -> Router {
    Router::new()
        .route(
            "/api/page-settings",
            get(show_page_settings).put(change_page_settings),
        )
        .route("/api/lessons", get(show_lessons).post(start_lesson))
        .route(
            "/api/mistake-practice",
            get(show_mistake_practice).post(start_mistake_practice),
        )
        .route("/api/practice", get(show_practice))
        .route("/api/practice/mistakes", get(show_mistakes))
        .route("/api/statistics", get(show_statistics))
        .route("/api/statistics/spot", get(show_spot_statistics))
        .route("/api/statistics/tests", get(show_tests))
        .route("/api/statistics/weak", get(show_weak_progress))
        .route("/api/statistics/weak/spot", get(show_weak_spot_progress))
        .route("/api/tests", post(start_test))
        .route("/api/timed-tests", post(start_timed_test))
        .route("/api/tests/{id}/keys", post(record_keys))
        .route("/api/tests/{id}/lines", post(add_line))
        .route("/api/tests/{id}/finish", post(finish_test))
        .route("/api/tests/{id}/results", get(show_results))
        .route("/api/tests/{id}/review", get(show_test_review))
        .route("/api/tests/{id}/weak-spots", get(show_test_weak_spots))
        .route("/api/weak-spots", get(show_weak_spots))
        .with_state(cases)
}

#[cfg(test)]
#[path = "axum_config_test.rs"]
mod axum_config_test;
