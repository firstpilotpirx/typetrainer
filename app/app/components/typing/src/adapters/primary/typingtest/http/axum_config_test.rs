use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use tower::ServiceExt as _;

use super::routes;
use crate::core::application::random_error::RandomError;
use crate::core::application::random_service::RandomService;
use crate::core::application::start_test_use_case::StartTestUseCase;
use crate::core::domain::word_list_value_object::WordListValueObject;

#[derive(Debug)]
struct FixedRandom;

impl RandomService for FixedRandom {
    fn number(&self) -> Result<u64, RandomError> {
        Ok(1)
    }
}

fn start() -> Arc<StartTestUseCase> {
    let list = WordListValueObject::from_entries(["their"]).unwrap();
    Arc::new(StartTestUseCase::new(
        list,
        Arc::default(),
        Arc::new(FixedRandom),
    ))
}

#[tokio::test]
async fn tests_are_started_with_post_only() {
    let request = Request::get("/api/tests").body(Body::empty()).unwrap();

    let response = routes(start()).oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
