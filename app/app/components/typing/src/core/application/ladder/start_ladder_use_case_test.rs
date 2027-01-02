use std::sync::{Arc, Mutex};

use super::{LadderChoiceEnum, StartLadderUseCase, StartTestError, TestHistoryAggregateRoot};
use crate::core::domain::ladder::ladder_wish_enum::LadderWishEnum;
use crate::core::domain::weakspot::spot_key_value_object::SpotKeyValueObject;
use crate::lib_test::{Outside, catalogue, length, spot, with_a_weak_r};
use crate::{LadderStartValueObject, LadderStepEnum, LayoutEnum, PracticeError, PracticeKindEnum};

/// The seconds of the usual practice of mistakes.
const SECONDS: u16 = 300;
const LETTERS: LadderWishEnum = LadderWishEnum::Kind(PracticeKindEnum::Letters);

fn start(
    history: TestHistoryAggregateRoot,
    choice: LadderChoiceEnum,
) -> Result<LadderStartValueObject, StartTestError> {
    let catalogue = Arc::new(catalogue(&["river", "their", "best"]));
    let random: Arc<Outside> = Arc::default();
    let start = StartLadderUseCase::new(catalogue, Arc::new(Mutex::new(history)), random);
    let test = start.execute(length(SECONDS), choice, LayoutEnum::Colemak)?;
    Ok(test.steps().unwrap().clone())
}

fn named(spots: &[SpotKeyValueObject]) -> Result<LadderStartValueObject, StartTestError> {
    start(<_>::default(), LadderChoiceEnum::Named(spots.to_vec()))
}

#[test]
fn the_worst_mistake_gets_the_first_three_lines() {
    let steps = start(with_a_weak_r(), LadderChoiceEnum::Worst(LETTERS)).unwrap();

    let r = spot(PracticeKindEnum::Letters, "r");
    assert_eq!(steps.spots, std::slice::from_ref(&r));
    assert_eq!(steps.lines.len(), 3);
    let mut lines = steps.lines.iter();
    assert!(lines.all(|line| line.spot == r && line.step == LadderStepEnum::Keys));
}

#[test]
fn named_mistakes_take_turns_by_kind() {
    let [b, r] = ["b", "r"].map(|name| spot(PracticeKindEnum::Letters, name));
    let word = spot(PracticeKindEnum::Words, "river");

    let steps = named(&[b.clone(), r.clone(), word.clone()]).unwrap();

    let order = [b, word, r];
    assert_eq!(steps.spots, order);
    let turns = steps.lines.into_iter().map(|line| line.spot);
    assert_eq!(turns.collect::<Vec<_>>(), order);
}

#[test]
fn only_practice_with_a_letter_names_the_layout() {
    let letter = spot(PracticeKindEnum::Letters, "b");
    let word = spot(PracticeKindEnum::Words, "river");

    let with_a_letter = named(&[word.clone(), letter]).unwrap();
    let of_words = named(&[word]).unwrap();

    assert_eq!(with_a_letter.layout, Some(LayoutEnum::Colemak));
    assert_eq!(of_words.layout, None);
}

#[test]
fn nothing_to_train_gives_no_practice() {
    let refused = start(<_>::default(), LadderChoiceEnum::Worst(LETTERS));

    let none = StartTestError::Practice(PracticeError::NoWeakSpot);
    assert_eq!(refused, Err(none));
}

#[test]
fn wrong_names_give_no_practice() {
    let b = spot(PracticeKindEnum::Letters, "b");
    let q = spot(PracticeKindEnum::Letters, "q");
    let refused = |spots: &[SpotKeyValueObject], error| {
        assert_eq!(named(spots), Err(StartTestError::Practice(error)));
    };

    refused(&[], PracticeError::NoSpot);
    let item = "b".to_owned();
    refused(&[b.clone(), b.clone()], PracticeError::SpotTwice { item });
    let item = "q".to_owned();
    refused(&[b, q], PracticeError::NotInWords { item });
}
