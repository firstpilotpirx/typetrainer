use super::TypingTestEntity;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::test_id_value_object::TestIdValueObject;
use crate::core::domain::test_words_value_object::TestWordsValueObject;
use crate::lib_test::{length, practice, start_by_steps, test_of};

#[test]
fn a_test_tells_its_id_length_words_and_practice() {
    let id = TestIdValueObject::from_numbers(1, 2);
    let words = TestWordsValueObject::new(vec!["their".to_owned()]);
    let choice = practice(PracticeKindEnum::Letters, "home-row", &[]);
    let test = TypingTestEntity::new(id.clone(), length(120), words.clone(), Some(choice.clone()));

    assert_eq!(test.id(), &id);
    assert_eq!(test.length(), length(120));
    assert_eq!(test.words(), &words);
    assert_eq!(test.practice(), Some(&choice));
}

#[test]
fn only_practice_by_mistakes_tells_what_it_trains() {
    let trained = |choice| test_of(choice).trained().map(<[String]>::to_vec);
    let choice = practice(PracticeKindEnum::Letters, "all", &["r"]);

    assert_eq!(trained(None), None);
    assert_eq!(trained(Some(choice.clone())), None);
    assert_eq!(
        trained(Some(choice.by_mistakes())),
        Some(vec!["r".to_owned()])
    );
}

#[test]
fn practice_by_steps_holds_the_words_of_its_lines() {
    let steps = start_by_steps(&["bnbn nbnb", "bbnn"]).steps.unwrap();
    let id = TestIdValueObject::from_numbers(1, 2);

    let test = TypingTestEntity::by_steps(id, length(300), steps.clone());

    assert_eq!(test.words().words(), ["bnbn", "nbnb", "bbnn"]);
    assert_eq!(test.steps(), Some(&steps));
    assert_eq!(test.practice(), None);
}
