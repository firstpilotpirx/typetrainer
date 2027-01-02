//! `POST /api/timed-tests`, `/api/mistake-practice` and `/api/lessons` with wrong bodies and a computer without random numbers.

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
async fn send(path: &str, body: &str) -> (StatusCode, String) {
    let ports = TypingPorts {
        words: Arc::new(FakeWordListRepository(vec![("their".to_owned(), 1)])),
        journal: Arc::new(FakeJournalRepository::default()),
        random: Arc::new(NoRandom),
        page_settings: Arc::new(FakePageSettingsRepository::default()),
        today: Arc::new(FakeTodayService::default()),
    };
    let router = TypingConfig::connect(ports).await.unwrap();
    let (status, answer) = call_json(&router, Method::POST, path, body.to_owned()).await;
    (status, answer["message"].as_str().unwrap().to_owned())
}

#[cfg(test)]
async fn is_refused(path: &str, body: &str) -> bool {
    let (status, message) = send(path, body).await;
    status == StatusCode::BAD_REQUEST && !message.is_empty()
}

#[tokio::test]
async fn a_wrong_body_is_refused_with_a_message() {
    for body in [r#"{"seconds":301}"#, r#"{"seconds":"60"}"#, "{}", "no json"] {
        assert!(is_refused("/api/timed-tests", body).await, "{body}");
    }
}

#[tokio::test]
async fn a_wrong_wish_for_practice_of_mistakes_is_refused_with_a_message() {
    let bodies = [
        r#"{"seconds":301,"of":"all"}"#,
        r#"{"seconds":300}"#,
        r#"{"seconds":300,"of":"games"}"#,
        r#"{"seconds":300,"of":"all","spots":[{"what":"letters","name":"h"}]}"#,
        r#"{"seconds":300,"of":"all","group":"all"}"#,
        "no json",
    ];
    for body in bodies {
        assert!(is_refused("/api/mistake-practice", body).await, "{body}");
    }
}

#[tokio::test]
async fn a_failure_of_the_trainer_is_told() {
    let calls = [
        ("/api/timed-tests", r#"{"seconds":60}"#),
        ("/api/mistake-practice", r#"{"seconds":60,"of":"all"}"#),
        ("/api/lessons", r#"{"what":"letters","items":["h"]}"#),
    ];
    for (path, body) in calls {
        let (status, message) = send(path, body).await;

        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{path}");
        assert!(message.contains("not ready"), "{message}");
    }
}
