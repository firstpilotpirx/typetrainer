use super::PeriodPartEnum;

#[test]
fn the_parts_differ() {
    assert_ne!(PeriodPartEnum::Now, PeriodPartEnum::Before);
}
