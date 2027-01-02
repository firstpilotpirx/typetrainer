use std::sync::Arc;

use crate::lib_test::{PORT, PortMocks};

#[test]
fn a_copy_shares_the_ports() {
    let ports = PortMocks::default().ports();

    assert!(Arc::ptr_eq(&ports.job, &ports.clone().job));
}

#[test]
fn the_trainer_is_where_it_was_started() {
    assert_eq!(PortMocks::mac(true).ports().running_port(PORT + 1), PORT);
    assert_eq!(
        PortMocks::mac(false).ports().running_port(PORT + 1),
        PORT + 1
    );
}
