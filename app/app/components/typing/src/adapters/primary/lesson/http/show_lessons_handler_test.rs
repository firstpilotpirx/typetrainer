use axum::Json;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use serde_json::Value;

use super::{ErrorResponse, LessonListResponse, show_lessons};
use crate::lib_test::use_cases;

async fn show(query: &str) -> Result<Json<LessonListResponse>, ErrorResponse> {
    let address = format!("/{query}").parse().unwrap();
    show_lessons(State(use_cases()), Query::try_from_uri(&address)).await
}

fn home_row(answer: &LessonListResponse) -> Vec<&str> {
    let home_row = answer.courses[0].parts[0].lessons.iter();
    home_row.map(|lesson| lesson.name.as_str()).collect()
}

#[tokio::test]
async fn only_what_the_words_allow_is_a_lesson() {
    let Json(answer) = show("").await.unwrap();

    assert_eq!(home_row(&answer), ["h"]);
}

#[tokio::test]
async fn the_lessons_follow_the_named_layout() {
    let Json(answer) = show("?layout=dvorak").await.unwrap();

    assert_eq!(home_row(&answer), ["h", "e", "t", "i", "home-row"]);
}

#[tokio::test]
async fn an_unknown_layout_is_refused_with_the_known_ones() {
    let refused = show("?layout=azerty").await.unwrap_err().into_response();

    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let body = axum::body::to_bytes(refused.into_body(), usize::MAX).await;
    let answer: Value = serde_json::from_slice(&body.unwrap()).unwrap();
    let message = answer["message"].as_str().unwrap();
    for known in ["qwerty", "colemak", "colemak_dh", "dvorak"] {
        assert!(message.contains(&format!("`{known}`")), "{message}");
    }
}
