use super::{LadderWishEnum, MistakePracticeResponse, SpotListValueObject};
use crate::PracticeKindEnum;
use crate::adapters::primary::weakspot::http::spot_list_response::SpotListStateResponse;

#[test]
fn every_choice_has_its_own_list() {
    let judged = |only: LadderWishEnum| {
        let pick = |wish| SpotListValueObject::from_ranked(wish == only, []);
        let answer = MistakePracticeResponse::of(pick);
        [
            answer.all,
            answer.letters,
            answer.combinations,
            answer.words,
            answer.numbers,
            answer.symbols,
        ]
        .map(|list| list.state == SpotListStateResponse::None)
    };

    let wishes = [
        LadderWishEnum::All,
        LadderWishEnum::Kind(PracticeKindEnum::Letters),
        LadderWishEnum::Kind(PracticeKindEnum::Combinations),
        LadderWishEnum::Kind(PracticeKindEnum::Words),
        LadderWishEnum::Kind(PracticeKindEnum::Numbers),
        LadderWishEnum::Kind(PracticeKindEnum::Symbols),
    ];
    for wish in wishes {
        assert_eq!(judged(wish), wishes.map(|other| other == wish));
    }
}
