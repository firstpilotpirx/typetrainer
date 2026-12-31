use super::{ITEMS, LadderItemsValueObject, RandomOrderDomainService};

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|&item| item.to_owned()).collect()
}

#[test]
fn a_line_ends_where_no_item_fits() {
    let (long, short) = ("a".repeat(40), "b".repeat(4));
    let items = LadderItemsValueObject::each(owned(&[&long, &short, "cc", "d"]));

    assert_eq!(items.into_line(), [long.as_str(), "cc"]);
}

#[test]
fn a_word_does_not_follow_itself_while_there_is_another() {
    let line = |items| LadderItemsValueObject::each(owned(items)).into_line();

    assert_eq!(line(&["a", "a", "b"]), ["a", "b", "a"]);
    assert_eq!(line(&["a", "a"]), ["a", "a"]);
    let long = "b".repeat(42);
    assert_eq!(line(&["a", "a", &long]), ["a"]);
}

#[test]
fn the_others_stand_between() {
    let order = &mut RandomOrderDomainService::new(1);

    let line = LadderItemsValueObject::mixed(&owned(&["b"]), &owned(&["x", "y"]), 3, order);
    let alone = LadderItemsValueObject::mixed(&owned(&["b"]), &[], 2, order);

    let line = line.into_line();
    let held = line.iter().step_by(3).all(|item| item == "b");
    assert!(held && line.iter().filter(|item| *item == "b").count() == ITEMS.div_ceil(3));
    assert_eq!(alone.into_line(), vec!["b"; ITEMS]);
}

#[test]
fn a_word_longer_than_a_line_has_no_room() {
    let room = [43, 44].map(|letters| LadderItemsValueObject::has_room(&"a".repeat(letters)));

    assert_eq!(room, [true, false]);
}
