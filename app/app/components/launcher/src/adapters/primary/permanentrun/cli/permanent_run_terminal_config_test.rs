use super::PermanentRunTerminalConfig;
use crate::core::application::permanent_run_error::PermanentRunError;
use crate::lib_test::{PORT, terminal};

#[test]
fn reads_the_port_or_says_what_is_wrong_with_the_settings() {
    let mut printed = Vec::new();

    assert_eq!(terminal(Some(PORT)).port(&mut printed), Ok(PORT));
    assert_eq!(printed, b"");

    assert_eq!(terminal(None).port(&mut printed), Err(1));
    assert!(String::from_utf8(printed).unwrap().contains("~/s.yaml"));
}

#[test]
fn gives_the_exit_code_of_what_it_prints() {
    let mut printed = Vec::new();

    let done = PermanentRunTerminalConfig::done(&mut printed, "done\n");
    let failed = terminal(None).failed(&mut printed, &PermanentRunError::NeedsMacos);

    assert_eq!((done, failed), (0, 1));
    assert_eq!(
        printed,
        "done\n✗ the permanent run needs macOS\n".as_bytes()
    );
}
