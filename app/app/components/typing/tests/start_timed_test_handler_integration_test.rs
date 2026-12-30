//! `POST /api/timed-tests` with wrong bodies and a computer without random numbers.

#[cfg(test)]
#[path = "support/call_json.rs"]
mod call_json;
#[cfg(test)]
#[path = "support/fake_journal_repository.rs"]
mod fake_journal_repository;
#[cfg(test)]
#[path = "support/fake_page_settings_repository.rs"]
mod fake_page_settings_repository;
#[cfg(test)]
#[path = "support/fake_today_service.rs"]
mod fake_today_service;
#[cfg(test)]
#[path = "support/fake_word_list_repository.rs"]
mod fake_word_list_repository;

use std::sync::Arc;

use axum::http::{Method, StatusCode};
use call_json::call_json;
use fake_journal_repository::FakeJournalRepository;
use fake_page_settings_repository::FakePageSettingsRepository;
use fake_today_service::FakeTodayService;
use fake_word_list_repository::FakeWordListRepository;
use typing::{RandomError, RandomService, TypingConfig, TypingPorts};

#[derive(Debug)]
struct NoRandom;

impl RandomService for NoRandom {
    fn number(&self) -> Result<u64, RandomError> {
        Err(RandomError {
            reason: "not ready".to_owned(),
        })
    }
}

#[cfg(test)]
async fn send(body: &str) -> (StatusCode, String) {
    let ports = TypingPorts {
        words: Arc::new(FakeWordListRepository(vec!["their".to_owned()])),
        journal: Arc::new(FakeJournalRepository::default()),
        random: Arc::new(NoRandom),
        page_settings: Arc::new(FakePageSettingsRepository::default()),
        today: Arc::new(FakeTodayService::default()),
    };
    let router = TypingConfig::connect(ports).await.unwrap();
    let (status, answer) =
        call_json(&router, Method::POST, "/api/timed-tests", body.to_owned()).await;
    (status, answer["message"].as_str().unwrap().to_owned())
}

#[tokio::test]
async fn a_wrong_body_is_refused_with_a_message() {
    for body in [r#"{"seconds":301}"#, r#"{"seconds":"60"}"#, "{}", "no json"] {
        let (status, message) = send(body).await;

        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert!(!message.is_empty(), "{body}");
    }
}

#[tokio::test]
async fn a_failure_of_the_trainer_is_told() {
    let (status, message) = send(r#"{"seconds":60}"#).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(message.contains("not ready"), "{message}");
}
