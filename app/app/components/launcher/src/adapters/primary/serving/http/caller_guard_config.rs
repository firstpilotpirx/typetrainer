//! Keeps pages of other sites away from the trainer.

use std::net::{IpAddr, Ipv6Addr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderName, HeaderValue, header};
use axum::middleware::{Next, from_fn_with_state};
use axum::response::{IntoResponse as _, Response};

use super::error_response::ErrorResponse;
use super::show_page_handler::CALLS;
use crate::core::domain::page_link_value_object::SCHEME;

/// The page loads only its own files and stands in no frame of another page.
const CONTENT_POLICY: &str = concat!(
    "default-src 'self'; base-uri 'none'; form-action 'none'; ",
    "frame-ancestors 'none'; object-src 'none'",
);
/// What the browser must keep to, on every answer.
const RULES: [(HeaderName, HeaderValue); 3] = [
    (
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static(CONTENT_POLICY),
    ),
    (
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    ),
    (
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    ),
];
const NEVER_KEPT: HeaderValue = HeaderValue::from_static("no-store");
const ASKED_AGAIN: HeaderValue = HeaderValue::from_static("no-cache");

/// The names this computer has beside its addresses.
#[derive(Debug, Clone)]
pub(crate) struct CallerGuardConfig {
    names: Arc<[String]>,
}

impl CallerGuardConfig {
    /// The guard of a computer with these names, one a line.
    pub(crate) fn of_names(names: &str) -> Self {
        Self {
            names: names.lines().map(str::to_owned).collect(),
        }
    }

    /// Lets only requests to this computer, from its own page, reach the routes.
    pub(crate) fn protect(self, routes: Router) -> Router {
        routes.layer(from_fn_with_state(self, guard))
    }

    /// A foreign name that was pointed at this computer is no name of it. A page of another
    /// site has another origin.
    fn allows(&self, headers: &HeaderMap) -> bool {
        let Some(host) = text(headers, &header::HOST) else {
            return false;
        };
        self.is_own(host)
            && (!headers.contains_key(header::ORIGIN)
                || text(headers, &header::ORIGIN).is_some_and(|origin| is_page(origin, host)))
    }

    fn is_own(&self, host: &str) -> bool {
        let name = without_port(host);
        let bracketed = name
            .strip_prefix('[')
            .and_then(|name| name.strip_suffix(']'));
        bracketed.map_or_else(
            || {
                name.parse::<IpAddr>()
                    .is_ok_and(|address| address.is_ipv4())
                    || self.names.iter().any(|own| own.eq_ignore_ascii_case(name))
            },
            |address| address.parse::<Ipv6Addr>().is_ok(),
        )
    }
}

fn text<'a>(headers: &'a HeaderMap, name: &HeaderName) -> Option<&'a str> {
    headers.get(name).and_then(|value| value.to_str().ok())
}

fn without_port(host: &str) -> &str {
    match host.rsplit_once(':') {
        Some((name, port)) if port.parse::<u16>().is_ok() => name,
        _ => host,
    }
}

fn is_page(origin: &str, host: &str) -> bool {
    origin
        .strip_prefix(SCHEME)
        .and_then(|rest| rest.strip_prefix("://"))
        .is_some_and(|place| place.eq_ignore_ascii_case(host))
}

async fn guard(State(own): State<CallerGuardConfig>, request: Request, next: Next) -> Response {
    let kept = if request.uri().path().starts_with(CALLS) {
        NEVER_KEPT
    } else {
        ASKED_AGAIN
    };
    let mut answer = if own.allows(request.headers()) {
        next.run(request).await
    } else {
        ErrorResponse::forbidden("only the page of this trainer may use it").into_response()
    };
    let headers = answer.headers_mut();
    headers.extend(RULES);
    headers.insert(header::CACHE_CONTROL, kept);
    answer
}

#[cfg(test)]
#[path = "caller_guard_config_test.rs"]
mod caller_guard_config_test;
