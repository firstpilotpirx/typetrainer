use super::{SpotTableValueObject, StatisticsValueObject};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

#[test]
fn every_table_is_cut_to_its_first_rows() {
    let mut typed_twice = SamplesValueObject::one(true, []);
    typed_twice.add(typed_twice);
    let keys = ["a", "b"].map(|name| SpotKeyValueObject::new(PracticeKindEnum::Words, name.into()));
    let table =
        || SpotTableValueObject::from_samples(keys.iter().map(|key| (key, typed_twice)).collect());
    let statistics = StatisticsValueObject {
        letters: table(),
        combinations: table(),
        words: table(),
        ..StatisticsValueObject::default()
    };

    let first = statistics.first(1);

    let tables = [first.letters, first.combinations, first.words];
    assert_eq!(
        tables.map(|table| (table.rows().len(), table.count())),
        [(1, 2); 3]
    );
}
