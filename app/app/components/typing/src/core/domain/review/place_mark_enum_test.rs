use super::PlaceMarkEnum;

#[test]
fn only_a_place_right_at_the_end_is_corrected() {
    assert_eq!(PlaceMarkEnum::of(true, false), PlaceMarkEnum::Right);
    assert_eq!(PlaceMarkEnum::of(true, true), PlaceMarkEnum::Corrected);
    assert_eq!(PlaceMarkEnum::of(false, true), PlaceMarkEnum::Wrong);
}
