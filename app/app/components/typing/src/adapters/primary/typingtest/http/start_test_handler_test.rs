use std::sync::Arc;

use axum::Json;
use axum::extract::State;

use super::start_test;
use crate::adapters::primary::typingtest::http::start_test_request::StartTestRequest;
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
async fn a_known_length_gives_a_test() {
    let request = StartTestRequest { seconds: 120 };

    let Json(answer) = start_test(State(start()), Ok(Json(request))).await.unwrap();

    assert_eq!(answer.seconds, 120);
}

#[tokio::test]
async fn another_length_gives_none() {
    let request = StartTestRequest { seconds: 30 };

    assert!(start_test(State(start()), Ok(Json(request))).await.is_err());
}
