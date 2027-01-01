use super::{WeakRowValueObject, WeakStateEnum};

#[test]
fn rows_of_other_states_differ() {
    let learned = WeakRowValueObject {
        name: "r".to_owned(),
        then: 88_000,
        now: 99_000,
        state: WeakStateEnum::Learned,
    };
    let better = WeakRowValueObject {
        state: WeakStateEnum::Better,
        ..learned.clone()
    };

    assert_ne!(learned, better);
}
