use std::sync::Arc;

use super::{RandomService, TestIdValueObject};
use crate::lib_test::Outside;

#[test]
fn an_id_takes_two_numbers() {
    let random: Arc<dyn RandomService> = Arc::new(Outside::default());

    let (id, _) = random.new_test().unwrap();
    assert_eq!(id, TestIdValueObject::from_numbers(1, 1));
    assert!(random.order().is_ok());
}
