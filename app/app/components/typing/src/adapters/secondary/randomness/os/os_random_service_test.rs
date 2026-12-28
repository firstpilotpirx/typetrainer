use super::OsRandomService;
use crate::core::application::random_service::RandomService as _;

#[test]
fn two_numbers_differ() {
    assert_ne!(
        OsRandomService.number().unwrap(),
        OsRandomService.number().unwrap()
    );
}
