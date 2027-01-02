//! What is counted for each test of a period.

use jiff::Timestamp;
use jiff::civil::Date;

use super::figures_value_object::FiguresValueObject;
use super::period_part_enum::PeriodPartEnum;
use super::progress_point_value_object::ProgressPointValueObject;
use super::progress_value_object::ProgressValueObject;
use super::slot_enum::SlotEnum;
use super::statistics_question_value_object::StatisticsQuestionValueObject;
use crate::core::domain::start_time_value_object::StartTimeValueObject;

/// The sums of one test and when it began.
#[derive(Debug)]
struct Moment<S> {
    day: Date,
    at: Timestamp,
    text: String,
    sums: S,
}

/// The sums of the tests of a period and of the one before it.
#[derive(Debug)]
pub(crate) struct PeriodSumsValueObject<S> {
    now: Vec<Moment<S>>,
    before: Vec<S>,
}

impl<S> Default for PeriodSumsValueObject<S> {
    fn default() -> Self {
        Self {
            now: Vec::new(),
            before: Vec::new(),
        }
    }
}

impl<S: Copy> PeriodSumsValueObject<S> {
    pub(crate) fn add(&mut self, part: PeriodPartEnum, start: &StartTimeValueObject, sums: S) {
        match part {
            PeriodPartEnum::Now => self.now.push(Moment {
                day: start.day(),
                at: start.instant(),
                text: start.as_str().to_owned(),
                sums,
            }),
            PeriodPartEnum::Before => self.before.push(sums),
        }
    }

    /// How many tests the period has.
    pub(crate) fn count(&self) -> usize {
        self.now.len()
    }

    /// The progress over the period, with the numbers `figures` finds in the sums of some tests.
    pub(crate) fn progress(
        self,
        question: StatisticsQuestionValueObject,
        figures: impl Fn(&[S]) -> Option<FiguresValueObject>,
    ) -> ProgressValueObject {
        let all: Vec<S> = self.now.iter().map(|test| test.sums).collect();
        ProgressValueObject {
            now: figures(&all),
            before: figures(&self.before),
            points: self.points(question, figures),
        }
    }

    /// The points of the period, the oldest first, with what `figures` finds in the sums of the
    /// tests of each; the sums are in the order typed.
    pub(crate) fn points<F>(
        &self,
        question: StatisticsQuestionValueObject,
        figures: impl Fn(&[S]) -> Option<F>,
    ) -> Vec<ProgressPointValueObject<F>> {
        let mut tests: Vec<&Moment<S>> = self.now.iter().collect();
        tests.sort_by_key(|test| (test.day, test.at));
        points(&tests, question, figures)
    }
}

fn points<S: Copy, F>(
    tests: &[&Moment<S>],
    question: StatisticsQuestionValueObject,
    figures: impl Fn(&[S]) -> Option<F>,
) -> Vec<ProgressPointValueObject<F>> {
    let (Some(first), Some(last)) = (tests.first(), tests.last()) else {
        return Vec::new();
    };
    let slot = question.period.slot(first.day, last.day);
    let origin = question.first_day().unwrap_or(first.day);
    let slot_of = |test: &Moment<S>| slot.start(test.day, origin);
    tests
        .chunk_by(|one, next| slot != SlotEnum::Test && slot_of(one) == slot_of(next))
        .filter_map(|held| {
            let start = held.first()?;
            let sums: Vec<S> = held.iter().map(|test| test.sums).collect();
            Some(ProgressPointValueObject {
                from: match slot {
                    SlotEnum::Test => start.text.clone(),
                    SlotEnum::Day
                    | SlotEnum::TwoDays
                    | SlotEnum::Week
                    | SlotEnum::Month
                    | SlotEnum::Quarter
                    | SlotEnum::Year => slot_of(start).to_string(),
                },
                slot,
                figures: figures(&sums)?,
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "period_sums_value_object_test.rs"]
mod period_sums_value_object_test;
