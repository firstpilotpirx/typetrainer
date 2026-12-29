use utoipa::OpenApi as _;

use super::OpenapiConfig;

#[test]
fn describes_the_trainer_and_its_status() {
    let api = OpenapiConfig::openapi();

    assert_eq!(api.info.title, "typetrainer");
    assert_eq!(api.info.version, env!("CARGO_PKG_VERSION"));
    assert!(api.paths.paths.contains_key("/api/status"));
}
