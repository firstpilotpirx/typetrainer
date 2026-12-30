use super::{SamplesValueObject, SpotKeyValueObject, SpotRowValueObject, SpotTableValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;

/// Letters with their right and wrong samples, each of 300 milliseconds.
fn table(letters: &[(&str, u32, u32)]) -> SpotTableValueObject {
    let spots: Vec<(SpotKeyValueObject, SamplesValueObject)> = letters
        .iter()
        .map(|&(name, right, wrong)| {
            let mut sum = SamplesValueObject::default();
            for at in 0..right + wrong {
                sum.add(SamplesValueObject::one(at < right, [TIME_MS]));
            }
            let key = SpotKeyValueObject::new(PracticeKindEnum::Letters, name.to_owned());
            (key, sum)
        })
        .collect();
    SpotTableValueObject::from_samples(spots.iter().map(|(key, sum)| (key, *sum)).collect())
}

const TIME_MS: u32 = 300;

fn names(table: &SpotTableValueObject) -> Vec<&str> {
    table.rows().iter().map(|row| row.name.as_str()).collect()
}

#[test]
fn known_accuracy_and_speed() {
    assert_eq!(
        table(&[("r", 88, 12)]).rows(),
        [SpotRowValueObject {
            name: "r".to_owned(),
            right: 88_000,
            speed: Some(40_000),
        }]
    );
}

#[test]
fn the_smallest_share_comes_first_and_few_samples_are_left_out() {
    let table = table(&[("b", 9, 1), ("a", 9, 1), ("q", 0, 9), ("r", 8, 2)]);

    assert_eq!(names(&table), ["r", "a", "b"]);
    assert_eq!(table.count(), 3);
}

#[test]
fn the_first_rows_still_tell_how_many_there_are() {
    let table = table(&[("a", 9, 1), ("b", 8, 2), ("c", 7, 3)]).first(1);

    assert_eq!(names(&table), ["c"]);
    assert_eq!(table.count(), 3);
}
