//! What a trainer answers before anything was typed or chosen.

#[path = "built_in_trainer.rs"]
mod built_in_trainer;

use axum::http::{Method, StatusCode};
use serde_json::Value;

use built_in_trainer::{built_in_trainer, call_json};

pub(crate) async fn first_answer(address: &str) -> (StatusCode, Value) {
    let folder = tempfile::tempdir().unwrap();
    let router = built_in_trainer(folder.path()).await;
    call_json(&router, Method::GET, address, String::new()).await
}
