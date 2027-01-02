use super::KeyboardEnum;

#[test]
fn an_ordinary_keyboard_is_the_normal_one() {
    assert_eq!(KeyboardEnum::default(), KeyboardEnum::Standard);
}

#[test]
fn every_keyboard_has_its_own_name() {
    let names = [
        "standard",
        "dactyl_3x5",
        "dactyl_3x6",
        "dactyl_4x6",
        "totem",
        "corne_3x5",
        "corne_3x6",
        "ferris_sweep",
        "lily58",
        "sofle",
        "kyria",
        "ergodox",
        "moonlander",
        "planck",
    ];

    assert_eq!(KeyboardEnum::ALL.map(KeyboardEnum::name), names);
}
