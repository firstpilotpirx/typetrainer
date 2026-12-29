use super::{PracticeKindEnum, SpotKeyValueObject};

fn key(kind: PracticeKindEnum, name: &str) -> SpotKeyValueObject {
    SpotKeyValueObject::new(kind, name.to_owned())
}

#[test]
fn a_common_kind_needs_more_samples() {
    let fewest = [
        (PracticeKindEnum::Letters, 10),
        (PracticeKindEnum::Combinations, 5),
        (PracticeKindEnum::Words, 2),
        (PracticeKindEnum::Numbers, 5),
        (PracticeKindEnum::Symbols, 5),
    ];

    for (kind, samples) in fewest {
        assert_eq!(key(kind, "x").fewest_samples(), samples, "{kind:?}");
    }
}

#[test]
fn the_shorter_comes_first_then_the_alphabet() {
    let mut keys = ["ing", "th", "ou"].map(|name| key(PracticeKindEnum::Combinations, name));

    keys.sort_by(SpotKeyValueObject::order);

    assert_eq!(keys.map(|key| key.name), ["ou", "th", "ing"]);
}
