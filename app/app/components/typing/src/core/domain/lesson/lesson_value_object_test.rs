use super::{LessonStateEnum, LessonValueObject};

#[test]
fn a_lesson_is_new_at_first() {
    let single = LessonValueObject::of_item("b".to_owned());
    let mix = LessonValueObject::of_mix("all".to_owned(), vec!["b".to_owned(), "r".to_owned()]);

    assert_eq!(single.items, ["b"]);
    assert!(!single.mix && mix.mix);
    assert_eq!([single.state, mix.state], [LessonStateEnum::New; 2]);
}
