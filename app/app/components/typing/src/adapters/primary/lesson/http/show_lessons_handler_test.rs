use axum::Json;
use axum::extract::State;

use super::show_lessons;
use crate::lib_test::use_cases;

#[tokio::test]
async fn only_what_the_words_allow_is_a_lesson() {
    let Json(answer) = show_lessons(State(use_cases())).await;

    let home_row = answer.courses[0].parts[0].lessons.iter();
    let names: Vec<&str> = home_row.map(|lesson| lesson.name.as_str()).collect();
    assert_eq!(names, ["h"]);
}
