use super::{LadderStepEnum, LadderStepRequest};

#[test]
fn every_name_is_a_step() {
    let read: Vec<LadderStepRequest> =
        serde_json::from_str(r#"["keys","combinations","words","mixed"]"#).unwrap();
    let steps: Vec<LadderStepEnum> = read.into_iter().map(LadderStepEnum::from).collect();

    assert_eq!(
        steps,
        [
            LadderStepEnum::Keys,
            LadderStepEnum::Combinations,
            LadderStepEnum::Words,
            LadderStepEnum::Mixed,
        ]
    );
}
