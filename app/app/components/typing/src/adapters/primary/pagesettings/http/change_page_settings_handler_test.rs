use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use super::{ChangePageSettingsRequest, change_page_settings};
use crate::lib_test::use_cases;

#[tokio::test]
async fn a_choice_reaches_the_kept_ones() {
    let cases = use_cases();
    let request = ChangePageSettingsRequest {
        enter_at_line_end: Some(true),
        ..<_>::default()
    };

    let status = change_page_settings(State(cases.clone()), Ok(Json(request))).await;

    assert_eq!(status.unwrap(), StatusCode::NO_CONTENT);
    assert!(cases.page_settings.show.execute().enter_at_line_end);
}
