use super::{KeyboardEnum, LayoutEnum, PageSettingsChangeValueObject, PageSettingsValueObject};

const KEPT: PageSettingsValueObject = PageSettingsValueObject {
    enter_at_line_end: true,
    keyboard: KeyboardEnum::Dactyl3x5,
    layout: LayoutEnum::Colemak,
    keyboard_in_lessons: true,
    keyboard_in_tests: false,
};

#[test]
fn a_change_leaves_the_other_choices() {
    let enter = PageSettingsChangeValueObject {
        enter_at_line_end: Some(false),
        ..<_>::default()
    };
    let keyboard = PageSettingsChangeValueObject {
        keyboard: Some(KeyboardEnum::Standard),
        ..<_>::default()
    };
    let layout = PageSettingsChangeValueObject {
        layout: Some(LayoutEnum::ColemakDh),
        ..<_>::default()
    };

    let after = [enter, keyboard, layout].map(|change| change.apply_to(KEPT));

    let expected = [
        PageSettingsValueObject {
            enter_at_line_end: false,
            ..KEPT
        },
        PageSettingsValueObject {
            keyboard: KeyboardEnum::Standard,
            ..KEPT
        },
        PageSettingsValueObject {
            layout: LayoutEnum::ColemakDh,
            ..KEPT
        },
    ];
    assert_eq!(after, expected);
    assert_eq!(
        <PageSettingsChangeValueObject>::default().apply_to(KEPT),
        KEPT
    );
}

#[test]
fn the_keyboard_below_the_text_is_changed_for_lessons_and_for_tests_apart() {
    let lessons = PageSettingsChangeValueObject {
        keyboard_in_lessons: Some(false),
        ..<_>::default()
    };
    let tests = PageSettingsChangeValueObject {
        keyboard_in_tests: Some(true),
        ..<_>::default()
    };

    let after = [lessons, tests].map(|change| change.apply_to(KEPT));

    let expected = [
        PageSettingsValueObject {
            keyboard_in_lessons: false,
            ..KEPT
        },
        PageSettingsValueObject {
            keyboard_in_tests: true,
            ..KEPT
        },
    ];
    assert_eq!(after, expected);
}
