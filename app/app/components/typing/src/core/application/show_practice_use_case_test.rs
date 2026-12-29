use std::sync::Arc;

use super::{PracticeCatalogueValueObject, ShowPracticeUseCase};
use crate::WordListValueObject;

#[test]
fn the_groups_of_the_word_list_are_shown() {
    let list = WordListValueObject::from_entries(["tea"]).unwrap();
    let catalogue = Arc::new(PracticeCatalogueValueObject::from_list(&list));
    let show = ShowPracticeUseCase::new(catalogue);

    let combinations = show.execute().iter().find(|group| group.id() == "2");

    assert_eq!(combinations.unwrap().items(), ["ea", "te"]);
}
