use super::LessonChoiceEnum;

#[test]
fn a_letter_and_a_mix_of_one_name_differ() {
    let name = "2".to_owned();

    assert_ne!(
        LessonChoiceEnum::Items(vec![name.clone()]),
        LessonChoiceEnum::Mix(name)
    );
}
