use super::{TypingResultValueObject, WeightedResultValueObject};

#[test]
fn a_test_weighs_its_counted_time() {
    let result = TypingResultValueObject {
        speed: 40_000,
        accuracy: 90_000,
        consistency: 70_000,
        speed_by_time: Vec::new(),
        trained: None,
    };

    let weighted = WeightedResultValueObject::new(&result, 60_000);

    assert_eq!(
        (weighted.speed, weighted.accuracy, weighted.consistency),
        (40_000, 90_000, 70_000)
    );
    assert_eq!(weighted.weight, 60_000);
    assert_eq!(WeightedResultValueObject::new(&result, 0).weight, 1);
}
