use super::{
    LadderCourseValueObject, LadderStartValueObject, LadderStepEnum, SpotKeyValueObject,
    TrainedMistakeValueObject,
};
use crate::core::domain::practice::practice_kind_enum::PracticeKindEnum;
use crate::lib_test::{MINUTE, ladder_line, length, presses, spot};

const KEYS: LadderStepEnum = LadderStepEnum::Keys;
const COMBINATIONS: LadderStepEnum = LadderStepEnum::Combinations;
const WORDS: LadderStepEnum = LadderStepEnum::Words;
const MIXED: LadderStepEnum = LadderStepEnum::Mixed;

/// The letters of a line; with its end it has 100 places.
const LETTERS: usize = 99;
/// Every third letter can be wrong, so no two wrong ones stand beside each other.
const APART: usize = 3;

/// A practice whose lines have 100 places.
struct Practice {
    start: LadderStartValueObject,
    typed: String,
}

impl Practice {
    fn of(spots: &[&SpotKeyValueObject]) -> Self {
        Self {
            start: LadderStartValueObject {
                spots: spots.iter().map(|&spot| spot.clone()).collect(),
                lines: Vec::new(),
            },
            typed: String::new(),
        }
    }

    /// A line that is not typed yet.
    fn ahead(mut self, spot: &SpotKeyValueObject, step: LadderStepEnum) -> Self {
        let line = ladder_line(spot, step, &"a".repeat(LETTERS));
        self.start.lines.push(line);
        self
    }

    /// Types the next line so many percent right.
    fn typed(mut self, right: usize) -> Self {
        let wrong = LETTERS + 1 - right;
        let is_wrong = |place: usize| place.is_multiple_of(APART) && place / APART < wrong;
        let letters = (0..LETTERS).map(|place| if is_wrong(place) { 'x' } else { 'a' });
        self.typed.extend(letters.chain([' ']));
        self
    }

    /// A line typed at once, so many percent right.
    fn line(self, spot: &SpotKeyValueObject, step: LadderStepEnum, right: usize) -> Self {
        self.ahead(spot, step).typed(right)
    }

    /// The line the trainer would give now, typed 100 % right.
    fn well(self) -> Self {
        let (spot, step) = self.next();
        self.line(&spot, step, LETTERS + 1)
    }

    fn course(&self) -> LadderCourseValueObject {
        let words = self.start.lines.iter().flat_map(|line| line.words.clone());
        let text: String = words.map(|word| word + " ").collect();
        let keys = presses(&text, &self.typed, 1);
        LadderCourseValueObject::after(&self.start, &keys, length(MINUTE))
    }

    fn next(&self) -> (SpotKeyValueObject, LadderStepEnum) {
        let course = self.course();
        let (spot, step) = course.next_turn().expect("a next line");
        (spot.clone(), step)
    }
}

fn b() -> SpotKeyValueObject {
    spot(PracticeKindEnum::Letters, "b")
}

fn ob() -> SpotKeyValueObject {
    spot(PracticeKindEnum::Combinations, "ob")
}

fn reached(
    spot: SpotKeyValueObject,
    shares: (u32, u32),
    step: LadderStepEnum,
    passed: bool,
) -> TrainedMistakeValueObject {
    TrainedMistakeValueObject {
        spot,
        first_right: shares.0,
        last_right: shares.1,
        step,
        passed,
    }
}

#[test]
fn a_line_typed_well_badly_or_fairly() {
    let after = |step, right| Practice::of(&[&b()]).line(&b(), step, right).next().1;

    assert_eq!(after(KEYS, 97), COMBINATIONS);
    let at_words = || {
        Practice::of(&[&b()])
            .line(&b(), KEYS, 100)
            .line(&b(), COMBINATIONS, 100)
    };
    assert_eq!(at_words().line(&b(), WORDS, 85).next().1, COMBINATIONS);
    assert_eq!(at_words().line(&b(), WORDS, 93).next().1, WORDS);
    assert_eq!(at_words().line(&b(), WORDS, 97).next().1, MIXED);
}

#[test]
fn a_late_line_of_a_step_already_left() {
    let practice = Practice::of(&[&b()])
        .ahead(&b(), KEYS)
        .ahead(&b(), KEYS)
        .typed(97)
        .typed(70);

    assert_eq!(practice.next().1, COMBINATIONS);
    assert_eq!(practice.course().last_right(), Some(70_000));
}

#[test]
fn turns_go_round() {
    let probably = spot(PracticeKindEnum::Words, "probably");
    let r = spot(PracticeKindEnum::Letters, "r");
    let round = [b(), ob(), probably, r, b()];
    let mut practice = Practice::of(&round.each_ref()[..4]);

    for spot in &round {
        assert_eq!(practice.next(), (spot.clone(), KEYS));
        practice = practice.ahead(spot, KEYS);
    }
    assert_eq!(practice.course().last_right(), None);
}

#[test]
fn a_passed_mistake_leaves_the_round() {
    let mut practice = Practice::of(&[&b(), &ob()]);
    for step in [KEYS, COMBINATIONS, WORDS, MIXED] {
        practice = practice.line(&b(), step, 97).line(&ob(), KEYS, 92);
    }

    for _ in 0..2 {
        assert_eq!(practice.next(), (ob(), KEYS));
        practice = practice.ahead(&ob(), KEYS);
    }
}

#[test]
fn when_all_have_passed_mixed_lines_go_on_in_turn() {
    let mut practice = Practice::of(&[&b(), &ob()]);
    for _ in [b(), ob()]
        .iter()
        .flat_map(|_| [KEYS, COMBINATIONS, WORDS, MIXED])
    {
        practice = practice.well();
    }
    let passed = practice.course().trained();

    assert!(passed.iter().all(|mistake| mistake.passed));
    for spot in [b(), ob(), b()] {
        assert_eq!(practice.next(), (spot.clone(), MIXED));
        practice = practice.line(&spot, MIXED, 70);
    }
    assert_eq!(practice.course().trained(), passed);
}

#[test]
fn the_summary_tells_passed_from_stopped() {
    let ght = spot(PracticeKindEnum::Combinations, "ght");
    let practice = Practice::of(&[&b(), &ght])
        .line(&b(), KEYS, 84)
        .line(&ght, KEYS, 80)
        .line(&b(), KEYS, 98)
        .line(&ght, KEYS, 96)
        .line(&b(), COMBINATIONS, 98)
        .line(&ght, COMBINATIONS, 96)
        .line(&b(), WORDS, 98)
        .line(&ght, WORDS, 92)
        .line(&b(), MIXED, 97);

    assert_eq!(
        practice.course().trained(),
        [
            reached(b(), (84_000, 97_000), MIXED, true),
            reached(ght, (80_000, 92_000), WORDS, false),
        ]
    );
}

#[test]
fn a_mistake_without_a_finished_line_is_not_in_the_summary() {
    let through = spot(PracticeKindEnum::Words, "through");
    let mut practice = Practice::of(&[&b(), &through])
        .line(&b(), KEYS, 92)
        .ahead(&through, KEYS);
    practice.typed += "aaa";

    let trained = practice.course().trained();

    assert_eq!(trained, [reached(b(), (92_000, 92_000), KEYS, false)]);
}
