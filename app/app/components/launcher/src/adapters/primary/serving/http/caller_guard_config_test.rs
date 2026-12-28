use std::net::Ipv4Addr;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Request, StatusCode, header};
use axum::routing::get;
use tower::ServiceExt as _;

use super::CallerGuardConfig;
use crate::core::domain::page_link_value_object::SCHEME;

fn guard() -> CallerGuardConfig {
    CallerGuardConfig::of_names("computer\n")
}

fn headers(pairs: &[(HeaderName, &str)]) -> HeaderMap {
    pairs
        .iter()
        .map(|(name, value)| (name.clone(), HeaderValue::from_str(value).unwrap()))
        .collect()
}

fn allows_host(host: &str) -> bool {
    guard().allows(&headers(&[(header::HOST, host)]))
}

fn allows_origin(origin: &str) -> bool {
    guard().allows(&headers(&[
        (header::HOST, "computer:4747"),
        (header::ORIGIN, origin),
    ]))
}

/// An address of a computer in a local network.
fn address() -> Ipv4Addr {
    Ipv4Addr::new(10, 0, 0, 7)
}

#[test]
fn takes_requests_to_this_computer() {
    for host in ["computer", "Computer:4747", "[::1]:4747", "[::1]"] {
        assert!(allows_host(host), "{host}");
    }
    assert!(allows_host(&address().to_string()));
    assert!(allows_host(&format!("{}:4747", address())));
}

#[test]
fn refuses_foreign_and_broken_host_names() {
    for host in [
        "trainer.example",
        "trainer.example:4747",
        "computer.trainer.example",
        "computer:4747:1",
        "[computer]",
        "",
    ] {
        assert!(!allows_host(host), "{host}");
    }
    assert!(!allows_host(&format!("{}.trainer.example", address())));
    assert!(!guard().allows(&HeaderMap::new()));
}

#[test]
fn takes_only_the_origin_of_the_own_page() {
    let page = |place: &str| format!("{SCHEME}://{place}");

    assert!(allows_origin(&page("computer:4747")));
    for origin in [
        page("trainer.example"),
        page("computer:4748"),
        "null".into(),
    ] {
        assert!(!allows_origin(&origin), "{origin}");
    }
    assert!(!allows_origin("ftp://computer:4747"));
}

#[tokio::test]
async fn every_answer_carries_the_rules_for_the_browser() {
    let routes = Router::new()
        .route("/", get(|| async { "page" }))
        .route("/api/a", get(|| async { "call" }));
    let routes = guard().protect(routes);

    for (path, host, status, kept) in [
        ("/", "computer", StatusCode::OK, "no-cache"),
        ("/api/a", "computer", StatusCode::OK, "no-store"),
        ("/api/a", "other", StatusCode::FORBIDDEN, "no-store"),
        ("/none", "computer", StatusCode::NOT_FOUND, "no-cache"),
    ] {
        let request = Request::get(path)
            .header(header::HOST, host)
            .body(Body::empty())
            .unwrap();
        let answer = routes.clone().oneshot(request).await.unwrap();
        assert_eq!(answer.status(), status, "{path}");
        assert_eq!(answer.headers()[header::CACHE_CONTROL], kept, "{path}");
        assert_eq!(answer.headers()[header::X_CONTENT_TYPE_OPTIONS], "nosniff");
        let policy = answer.headers()[header::CONTENT_SECURITY_POLICY]
            .to_str()
            .unwrap();
        assert!(policy.starts_with("default-src 'self';"), "{policy}");
    }
}
