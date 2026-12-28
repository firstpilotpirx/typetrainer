use std::borrow::Cow;

use axum::extract::State;
use axum::http::{StatusCode, Uri, header};
use http_body_util::BodyExt as _;

use super::show_page;

fn page(file: &str) -> Option<Cow<'static, [u8]>> {
    match file {
        "index.html" => Some(Cow::Borrowed(b"start")),
        "assets/a.js" => Some(Cow::Borrowed(b"code")),
        _ => None,
    }
}

async fn shown(address: &'static str) -> (StatusCode, String, String) {
    let response = show_page(State(page), Uri::from_static(address)).await;
    let kind = response.headers()[header::CONTENT_TYPE]
        .to_str()
        .unwrap()
        .to_owned();
    let status = response.status();
    let body = response.into_body().collect().await.unwrap().to_bytes();
    (status, kind, String::from_utf8(body.to_vec()).unwrap())
}

#[tokio::test]
async fn gives_the_files_of_the_page() {
    let start = (
        StatusCode::OK,
        "text/html; charset=utf-8".to_owned(),
        "start".to_owned(),
    );
    assert_eq!(shown("/").await, start);
    assert_eq!(shown("/index.html").await, start);
    assert_eq!(shown("/assets/a.js").await.2, "code");
}

#[tokio::test]
async fn an_unknown_file_or_call_is_not_found() {
    for address in ["/other", "/api/other", "/api"] {
        let (status, kind, body) = shown(address).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(kind, "application/json");
        assert!(body.contains("message"), "{body}");
    }
}
