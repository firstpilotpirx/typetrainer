use super::TestEndEnum;

#[test]
fn a_stopped_test_did_not_run_out_of_time() {
    assert_ne!(TestEndEnum::Stopped, TestEndEnum::Time);
}
