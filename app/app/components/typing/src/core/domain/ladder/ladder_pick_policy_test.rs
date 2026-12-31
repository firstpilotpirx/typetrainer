use super::{LadderPickPolicy, LadderWishEnum, WeakSpotTotalsValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;
use crate::core::domain::weakspot::weak_spot_value_object::WeakSpotValueObject;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::{presses, spot, spot_names, start_of_text};

const DAY: &str = "2026-01-31";
const TIMES: usize = 20;

/// The totals after every text was typed 20 times, so many of them wrong at one place: the text,
/// what was typed for it and how often that.
fn after(list: &[&str], typed: &[(&str, &str, usize)]) -> WeakSpotTotalsValueObject {
    let list = WordListValueObject::from_entries(list.iter().copied()).unwrap();
    let mut totals = WeakSpotTotalsValueObject::new(&list);
    for (word, wrong_word, wrong) in typed {
        let text = vec![*word; TIMES].join(" ");
        let mut words = vec![*wrong_word; *wrong];
        words.resize(TIMES, word);
        totals.add(
            &start_of_text(DAY, &text),
            &presses(&text, &words.join(" "), 1),
        );
    }
    totals
}

#[test]
fn all_kinds() {
    let list = ["their", "ability", "bring", "smoke"];
    let totals = after(
        &list,
        &[
            ("b", "x", 8),
            ("r", "x", 7),
            ("n", "x", 6),
            ("ab", "éb", 8),
            ("mo", "éo", 7),
            ("ri", "éi", 6),
            ("their", "éheir", 8),
            ("smoke", "émoke", 7),
            ("bring", "éring", 6),
        ],
    );

    let picked = LadderPickPolicy::pick(&totals, LadderWishEnum::All);

    let kinds: Vec<PracticeKindEnum> = picked
        .spots()
        .iter()
        .map(WeakSpotValueObject::kind)
        .collect();
    let [letters, combinations, words] = [
        PracticeKindEnum::Letters,
        PracticeKindEnum::Combinations,
        PracticeKindEnum::Words,
    ];
    assert_eq!(
        kinds,
        [letters, letters, combinations, combinations, words, words]
    );
    assert_eq!(picked.state(), SpotListStateEnum::Found);
    for pair in picked.spots().chunks(2) {
        assert!(pair[0].right() <= pair[1].right());
    }
    assert_eq!(spot_names(&picked)[4..], ["their", "smoke"]);
}

#[test]
fn one_kind_gives_its_three_worst() {
    let typed = [("b", "x", 8), ("r", "x", 7), ("n", "x", 6), ("t", "x", 5)];
    let totals = after(&["their", "bring"], &typed);

    let picked = LadderPickPolicy::pick(&totals, LadderWishEnum::Kind(PracticeKindEnum::Letters));

    assert_eq!(spot_names(&picked), ["b", "r", "n"]);
}

#[test]
fn a_letter_no_word_holds_is_not_picked() {
    let totals = after(&["their"], &[("q", "x", 8), ("r", "x", 2)]);

    let picked = LadderPickPolicy::pick(&totals, LadderWishEnum::Kind(PracticeKindEnum::Letters));

    assert_eq!(spot_names(&picked), ["r"]);
}

#[test]
fn overlapping_combinations() {
    let totals = after(
        &["probably", "robab", "roba", "ght"],
        &[
            ("robab", "éobab", 10),
            ("roba", "éoba", 2),
            ("ght", "éht", 5),
        ],
    );
    let wish = LadderWishEnum::Kind(PracticeKindEnum::Combinations);

    for wish in [wish, LadderWishEnum::All] {
        let picked = LadderPickPolicy::pick(&totals, wish);
        let combinations = picked
            .spots()
            .iter()
            .filter(|spot| spot.kind() == PracticeKindEnum::Combinations);
        let names: Vec<&str> = combinations.map(WeakSpotValueObject::name).collect();
        assert!(names.contains(&"robab"), "{names:?}");
        assert!(!names.contains(&"roba"), "{names:?}");
        assert!(names.iter().any(|name| "ght".contains(name)), "{names:?}");
    }
}

#[test]
fn nothing_to_pick_tells_too_few_samples_from_no_mistakes() {
    let kind = LadderWishEnum::Kind(PracticeKindEnum::Letters);
    let nothing = after(&["their"], &[]);
    let well = after(&["their"], &[("t", "t", 0)]);

    for wish in [kind, LadderWishEnum::All] {
        let states = [&nothing, &well].map(|totals| LadderPickPolicy::pick(totals, wish).state());
        assert_eq!(
            states,
            [SpotListStateEnum::TooFew, SpotListStateEnum::NoSpot]
        );
    }
    let digits = LadderWishEnum::Kind(PracticeKindEnum::Numbers);
    assert_eq!(
        LadderPickPolicy::pick(&well, digits).state(),
        SpotListStateEnum::TooFew
    );
}

#[test]
fn the_kinds_take_turns() {
    let [b, r] = ["b", "r"].map(|name| spot(PracticeKindEnum::Letters, name));
    let ob = spot(PracticeKindEnum::Combinations, "ob");
    let probably = spot(PracticeKindEnum::Words, "probably");

    let turns = LadderPickPolicy::turns(vec![b.clone(), r.clone(), ob.clone(), probably.clone()]);

    assert_eq!(turns, [b, ob, probably, r]);
}
