//! Shows the courses and how far their lessons are.

use std::sync::{Arc, Mutex, PoisonError};

use crate::core::domain::lesson::lesson_catalogue_domain_service::LessonCatalogueDomainService;
use crate::core::domain::lesson::lesson_course_value_object::LessonCourseValueObject;
use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::test_history_aggregate_root::TestHistoryAggregateRoot;

/// Knows every course of the word list.
#[derive(Debug)]
pub(crate) struct ShowLessonsUseCase {
    courses: Vec<LessonCourseValueObject>,
    history: Arc<Mutex<TestHistoryAggregateRoot>>,
}

impl ShowLessonsUseCase {
    pub(crate) fn new(
        catalogue: &PracticeCatalogueValueObject,
        history: Arc<Mutex<TestHistoryAggregateRoot>>,
    ) -> Self {
        Self {
            courses: LessonCatalogueDomainService::courses(catalogue),
            history,
        }
    }

    /// The courses in the order to show, every lesson with its state now.
    pub(crate) fn execute(&self) -> Vec<LessonCourseValueObject> {
        let history = self.history.lock().unwrap_or_else(PoisonError::into_inner);
        let courses = self.courses.iter().cloned();
        courses
            .map(|course| history.lessons().shown(course, history.spots()))
            .collect()
    }
}

#[cfg(test)]
#[path = "show_lessons_use_case_test.rs"]
mod show_lessons_use_case_test;
