use serde_json::json;

use super::{SpotTableResponse, SpotTableValueObject};
use crate::PracticeKindEnum;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

#[test]
fn a_table_tells_how_many_rows_there_are_even_when_some_are_left_out() {
    let keys = ["one", "two"]
        .map(|name| SpotKeyValueObject::new(PracticeKindEnum::Words, name.to_owned()));
    let twice = |right, times_ms: Option<u32>| {
        let mut sum = SamplesValueObject::one(right, times_ms);
        sum.add(SamplesValueObject::one(true, times_ms));
        sum
    };
    let samples = [twice(false, None), twice(true, Some(300))];
    let table = SpotTableValueObject::from_samples(keys.iter().zip(samples).collect());
    let told = |table| serde_json::to_value(SpotTableResponse::from(&table)).unwrap();

    let [one, two] = [
        json!({ "name": "one", "right": 50.0 }),
        json!({ "name": "two", "right": 100.0, "speed": 40.0 }),
    ];
    assert_eq!(
        told(table.clone()),
        json!({ "count": 2, "rows": [one, two] })
    );
    assert_eq!(told(table.first(1)), json!({ "count": 2, "rows": [one] }));
}
