use utoipa::OpenApi as _;

use super::OpenapiConfig;

#[test]
fn describes_every_call() {
    let api = OpenapiConfig::openapi();

    let paths: Vec<&str> = api.paths.paths.keys().map(String::as_str).collect();
    assert_eq!(
        paths,
        [
            "/api/lessons",
            "/api/mistake-practice",
            "/api/page-settings",
            "/api/practice",
            "/api/practice/mistakes",
            "/api/statistics",
            "/api/statistics/spot",
            "/api/statistics/tests",
            "/api/statistics/weak",
            "/api/statistics/weak/spot",
            "/api/tests",
            "/api/tests/{id}/finish",
            "/api/tests/{id}/keys",
            "/api/tests/{id}/lines",
            "/api/tests/{id}/results",
            "/api/tests/{id}/review",
            "/api/tests/{id}/weak-spots",
            "/api/timed-tests",
            "/api/weak-spots",
        ]
    );
}
