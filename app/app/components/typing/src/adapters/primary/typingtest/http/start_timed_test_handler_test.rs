use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse as _;
use http_body_util::BodyExt as _;

use super::start_timed_test;
use crate::adapters::primary::typingtest::http::practice_request::{
    PracticeKindRequest, PracticeRequest, PracticeWayRequest,
};
use crate::adapters::primary::typingtest::http::start_timed_test_request::StartTimedTestRequest;
use crate::lib_test::{MINUTE, use_cases};

#[tokio::test]
async fn an_own_length_gives_a_test() {
    let request = StartTimedTestRequest {
        seconds: 90,
        practice: None,
    };

    let Json(answer) = start_timed_test(State(use_cases()), Ok(Json(request)))
        .await
        .unwrap();

    assert_eq!(answer.seconds, 90);
}

#[tokio::test]
async fn a_refused_length_names_the_allowed_ones() {
    let request = StartTimedTestRequest {
        seconds: 9,
        practice: None,
    };

    let refused = start_timed_test(State(use_cases()), Ok(Json(request)))
        .await
        .unwrap_err()
        .into_response();

    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    let body = refused.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(
        body.as_ref(),
        br#"{"message":"seconds is a whole number from 10 to 300"}"#
    );
}

async fn practice(what: PracticeKindRequest, group: &str, chosen: &[&str]) -> (StatusCode, String) {
    let request = StartTimedTestRequest {
        seconds: MINUTE,
        practice: Some(PracticeRequest {
            what,
            group: group.to_owned(),
            chosen: chosen.iter().map(|&item| item.to_owned()).collect(),
            capitals: false,
            by: PracticeWayRequest::Random,
        }),
    };
    let answer = start_timed_test(State(use_cases()), Ok(Json(request))).await;
    let response = answer.into_response();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn a_practice_the_list_cannot_give_is_refused_with_its_reason() {
    let refused = [
        practice(PracticeKindRequest::Letters, "thumbs", &[]).await,
        practice(PracticeKindRequest::Letters, "home-row", &["q"]).await,
        practice(PracticeKindRequest::Words, "long", &[]).await,
    ];

    for ((status, body), reason) in refused.iter().zip(["thumbs", "home-row", "no such word"]) {
        assert_eq!(*status, StatusCode::BAD_REQUEST);
        assert!(body.contains(reason), "{body}");
    }
    let (status, body) = practice(PracticeKindRequest::Letters, "all", &["h"]).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.contains("hhhh"), "{body}");
}
