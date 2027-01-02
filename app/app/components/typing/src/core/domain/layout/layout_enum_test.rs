use super::LayoutEnum;

#[test]
fn qwerty_is_the_normal_layout() {
    assert_eq!(LayoutEnum::default(), LayoutEnum::Qwerty);
}

#[test]
fn the_layouts_are_named_for_the_kept_choices() {
    let named = LayoutEnum::ALL.map(LayoutEnum::name);

    assert_eq!(named, ["qwerty", "colemak", "colemak_dh", "dvorak"]);
}

#[test]
fn every_row_is_learned_from_the_index_finger_outwards() {
    for (layout, rows) in [
        (LayoutEnum::Qwerty, ["rueiwotyqp", "fjdksalgh", "vmcnbxz"]),
        (LayoutEnum::Colemak, ["plfuwygjq", "tnseraiodh", "vmckbxz"]),
        (
            LayoutEnum::ColemakDh,
            ["plfuwybjq", "tnseraiogm", "dhckvxz"],
        ),
        (LayoutEnum::Dvorak, ["pgcryfl", "uhetoansid", "kmjbxqwvz"]),
    ] {
        assert_eq!(layout.lesson_rows(), rows, "{layout:?}");
    }
}

#[test]
fn the_rows_and_the_hands_read_from_left_to_right() {
    for (layout, rows, hands) in [
        (
            LayoutEnum::Qwerty,
            ["qwertyuiop", "asdfghjkl", "zxcvbnm"],
            ["qwertasdfgzxcvb", "yuiophjklnm"],
        ),
        (
            LayoutEnum::Colemak,
            ["qwfpgjluy", "arstdhneio", "zxcvbkm"],
            ["qwfpgarstdzxcvb", "jluyhneiokm"],
        ),
        (
            LayoutEnum::ColemakDh,
            ["qwfpbjluy", "arstgmneio", "zxcdvkh"],
            ["qwfpbarstgzxcdv", "jluymneiokh"],
        ),
        (
            LayoutEnum::Dvorak,
            ["pyfgcrl", "aoeuidhtns", "qjkxbmwvz"],
            ["pyaoeuiqjkx", "fgcrldhtnsbmwvz"],
        ),
    ] {
        assert_eq!(layout.rows(), rows, "{layout:?}");
        assert_eq!(layout.hands(), hands, "{layout:?}");
    }
}
