use std::sync::Arc;

use super::ShowMistakesUseCase;
use crate::core::domain::weakspot::spot_list_state_enum::SpotListStateEnum;
use crate::lib_test::catalogue;

#[test]
fn every_group_has_its_mistakes() {
    let catalogue = Arc::new(catalogue(&["their"]));
    let show = ShowMistakesUseCase::new(Arc::clone(&catalogue), <_>::default());

    let mistakes = show.execute();

    assert_eq!(mistakes.len(), catalogue.groups().len());
    let too_few = |list: &super::SpotListValueObject| list.state() == SpotListStateEnum::TooFew;
    assert!(mistakes.iter().all(|(_, list)| too_few(list)));
}
