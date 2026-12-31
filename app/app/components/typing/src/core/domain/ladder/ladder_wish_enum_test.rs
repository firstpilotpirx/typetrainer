use super::{LadderWishEnum, PracticeKindEnum};

#[test]
fn all_is_not_one_kind() {
    assert_ne!(
        LadderWishEnum::All,
        LadderWishEnum::Kind(PracticeKindEnum::Letters)
    );
}
