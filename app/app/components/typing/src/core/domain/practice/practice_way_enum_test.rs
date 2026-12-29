use super::PracticeWayEnum;

#[test]
fn practice_is_random_unless_told_otherwise() {
    assert_eq!(PracticeWayEnum::default(), PracticeWayEnum::Random);
}
