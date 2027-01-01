use super::LessonPartValueObject;

fn names(part: &LessonPartValueObject) -> Vec<&str> {
    part.lessons.iter().map(|one| one.name.as_str()).collect()
}

#[test]
fn a_part_with_one_lesson_only_has_no_mix() {
    let part = |items: &[&str]| {
        let items = items.iter().map(|&item| item.to_owned()).collect();
        LessonPartValueObject::with_mix("home-row", items)
    };

    assert_eq!(names(&part(&["f"])), ["f"]);
    assert_eq!(names(&part(&["f", "j"])), ["f", "j", "home-row"]);
    assert_eq!(names(&part(&[])), [""; 0]);
}
