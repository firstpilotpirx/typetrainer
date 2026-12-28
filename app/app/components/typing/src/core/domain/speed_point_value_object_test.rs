use super::SpeedPointValueObject;

#[test]
fn the_same_speed_at_another_second_is_another_point() {
    let point = |second| SpeedPointValueObject {
        second,
        speed: 40_000,
    };

    assert_ne!(point(5), point(10));
}
