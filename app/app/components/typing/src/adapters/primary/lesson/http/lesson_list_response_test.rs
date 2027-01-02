use super::{LessonCourseValueObject, LessonListResponse};
use crate::PracticeKindEnum;
use crate::adapters::primary::weakspot::http::practice_kind_response::PracticeKindResponse;

#[test]
fn the_courses_keep_their_order() {
    let kinds = [PracticeKindEnum::Words, PracticeKindEnum::Letters];
    let courses = kinds.map(|kind| LessonCourseValueObject {
        kind,
        parts: Vec::new(),
    });

    let answer = LessonListResponse::from(courses.as_slice());

    let order = answer.courses.iter().map(|course| course.what);
    let expected = [PracticeKindResponse::Words, PracticeKindResponse::Letters];
    assert!(order.eq(expected));
}
