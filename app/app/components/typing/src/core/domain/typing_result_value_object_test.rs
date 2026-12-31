use super::TypingResultValueObject;

#[test]
fn results_with_the_same_figures_are_the_same() {
    let result = |speed| TypingResultValueObject {
        speed,
        accuracy: 100_000,
        consistency: 100_000,
        speed_by_time: Vec::new(),
        trained: None,
    };

    assert_eq!(result(40_000), result(40_000));
    assert_ne!(result(40_000), result(41_000));
}
