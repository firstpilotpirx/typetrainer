use super::LadderStepEnum;

#[test]
fn the_steps_follow_each_other_and_stop_at_the_ends() {
    let steps = [
        LadderStepEnum::Keys,
        LadderStepEnum::Combinations,
        LadderStepEnum::Words,
        LadderStepEnum::Mixed,
    ];

    for pair in steps.windows(2) {
        assert!(pair[0] < pair[1]);
        assert_eq!((pair[0].next(), pair[1].back()), (pair[1], pair[0]));
    }
    assert_eq!(LadderStepEnum::Mixed.next(), LadderStepEnum::Mixed);
    assert_eq!(LadderStepEnum::Keys.back(), LadderStepEnum::Keys);
}
