use super::WeakStateEnum;

#[test]
fn shares_are_compared_in_whole_percent() {
    let change = WeakStateEnum::of_change;

    assert_eq!(change(81_500, 82_499), WeakStateEnum::Same);
    assert_eq!(change(81_499, 81_500), WeakStateEnum::Better);
    assert_eq!(change(81_500, 81_499), WeakStateEnum::Worse);
}
