use std::sync::{Arc, Mutex};

use super::{LadderWishEnum, ShowLadderUseCase};
use crate::PracticeKindEnum;
use crate::lib_test::{spot_names, with_a_weak_r};

#[test]
fn a_wish_picks_from_the_finished_tests() {
    let show = ShowLadderUseCase::new(Arc::new(Mutex::new(with_a_weak_r())));
    let letters = LadderWishEnum::Kind(PracticeKindEnum::Letters);
    let digits = LadderWishEnum::Kind(PracticeKindEnum::Numbers);

    assert_eq!(spot_names(&show.execute(letters)), ["r"]);
    assert_eq!(spot_names(&show.execute(digits)), <[&str; 0]>::default());
}
