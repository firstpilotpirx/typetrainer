use super::PermanentRunStateEnum;

#[test]
fn a_silent_trainer_is_not_turned_off() {
    let silent = PermanentRunStateEnum::Silent {
        port: 4747,
        last_lines: Vec::new(),
        failed_update: None,
    };

    assert_ne!(silent, PermanentRunStateEnum::Off);
}
