//! Every spot up to now.

use std::collections::HashMap;

use jiff::civil::Date;

use super::spot_course_value_object::SpotCourseValueObject;
use super::weak_kind_value_object::WeakKindValueObject;
use super::weak_row_value_object::WeakRowValueObject;
use super::weak_state_enum::WeakStateEnum;
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::core::domain::statistics::progress_point_value_object::ProgressPointValueObject;
use crate::core::domain::weakspot::samples_value_object::SamplesValueObject;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;

/// The kinds whose progress is counted.
pub(crate) const WEAK_KINDS: [PracticeKindEnum; 3] = [
    PracticeKindEnum::Letters,
    PracticeKindEnum::Combinations,
    PracticeKindEnum::Words,
];

/// The samples of some spots, each by its number.
pub(crate) type NumberedSamples = Vec<(usize, SamplesValueObject)>;

/// The courses of the spots, each found by its number, and how many of each kind are weak.
#[derive(Debug, Default)]
pub(crate) struct SpotCoursesValueObject {
    numbers: HashMap<SpotKeyValueObject, usize>,
    courses: Vec<SpotCourseValueObject>,
    weak: [usize; WEAK_KINDS.len()],
    typed_before: bool,
}

impl SpotCoursesValueObject {
    /// The samples of one test by the numbers of its spots; digits and symbols are left out.
    pub(crate) fn numbered(
        &mut self,
        spots: HashMap<SpotKeyValueObject, SamplesValueObject>,
    ) -> NumberedSamples {
        spots
            .into_iter()
            .filter(|(key, _)| WEAK_KINDS.contains(&key.kind))
            .map(|(key, samples)| (self.number(key), samples))
            .collect()
    }

    fn number(&mut self, key: SpotKeyValueObject) -> usize {
        if let Some(&number) = self.numbers.get(&key) {
            return number;
        }
        let number = self.courses.len();
        self.courses.push(SpotCourseValueObject::new(key.clone()));
        self.numbers.insert(key, number);
        number
    }

    /// Takes in a test from before the period.
    pub(crate) fn add_before(&mut self, day: Date, samples: NumberedSamples) {
        self.typed_before = true;
        for (number, samples) in samples {
            if let Some(course) = self.courses.get_mut(number) {
                course.add(day, samples);
            }
        }
    }

    /// Ends the last day before the period.
    pub(crate) fn begin_period(&mut self) {
        for course in &mut self.courses {
            course.begin_period();
        }
        let courses = &self.courses;
        self.weak = WEAK_KINDS.map(|kind| {
            let weak = courses.iter().filter(|course| course.is_weak());
            weak.filter(|course| course.key().kind == kind).count()
        });
    }

    /// Takes in what was typed in the period and gives back how many of each kind are weak then.
    pub(crate) fn add(
        &mut self,
        day: Date,
        samples: impl IntoIterator<Item = (usize, SamplesValueObject)>,
    ) -> [usize; WEAK_KINDS.len()] {
        for (number, samples) in samples {
            let Some(course) = self.courses.get_mut(number) else {
                continue;
            };
            let was_weak = course.is_weak();
            course.add(day, samples);
            course.judge();
            let kind = course.key().kind;
            for (weak, _) in self
                .weak
                .iter_mut()
                .zip(WEAK_KINDS)
                .filter(|&(_, of)| of == kind)
            {
                *weak = *weak + usize::from(course.is_weak()) - usize::from(was_weak);
            }
        }
        self.weak
    }

    pub(crate) fn end_day(&mut self) {
        for course in &mut self.courses {
            course.end_day();
        }
    }

    /// The spots of a kind that were weak in the period, with its points.
    pub(crate) fn of_kind(
        &self,
        kind: PracticeKindEnum,
        points: Vec<ProgressPointValueObject<usize>>,
    ) -> WeakKindValueObject {
        let rows = self.rows(kind);
        let in_state = |state| rows.iter().filter(|row| row.state == state).count();
        WeakKindValueObject {
            weak: self.courses_of(kind).filter(|one| one.is_weak()).count(),
            learned: in_state(WeakStateEnum::Learned),
            new: in_state(WeakStateEnum::New),
            judged: self.courses_of(kind).any(SpotCourseValueObject::is_judged),
            points,
            count: rows.len(),
            rows,
        }
    }

    fn courses_of(&self, kind: PracticeKindEnum) -> impl Iterator<Item = &SpotCourseValueObject> {
        let courses = self.courses.iter();
        courses.filter(move |course| course.key().kind == kind)
    }

    /// The rows of a kind: the weak ones first, then by the share now and by the name.
    fn rows(&self, kind: PracticeKindEnum) -> Vec<WeakRowValueObject> {
        let row_of = |course| {
            let (now, row) = SpotCourseValueObject::row(course, self.typed_before)?;
            Some((course, now, row))
        };
        let mut shown: Vec<(
            &SpotCourseValueObject,
            SamplesValueObject,
            WeakRowValueObject,
        )> = self.courses_of(kind).filter_map(row_of).collect();
        shown.sort_by(|(course, now, _), (other, others, _)| {
            let weak_first = other.is_weak().cmp(&course.is_weak());
            weak_first
                .then_with(|| now.compare_share(*others))
                .then_with(|| course.key().order(other.key()))
        });
        shown.into_iter().map(|(_, _, row)| row).collect()
    }
}

#[cfg(test)]
#[path = "spot_courses_value_object_test.rs"]
mod spot_courses_value_object_test;
