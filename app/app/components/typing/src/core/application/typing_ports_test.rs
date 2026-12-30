use std::sync::Arc;

use crate::lib_test::{Outside, ports_to};

#[test]
fn a_copy_of_the_ports_reaches_the_same_things() {
    let ports = ports_to(&Arc::new(Outside::default()));

    let copy = ports.clone();

    assert!(Arc::ptr_eq(&ports.words, &copy.words));
    assert!(Arc::ptr_eq(&ports.journal, &copy.journal));
    assert!(Arc::ptr_eq(&ports.page_settings, &copy.page_settings));
    assert!(Arc::ptr_eq(&ports.today, &copy.today));
    assert_eq!(copy.random.number(), Ok(1));
}
