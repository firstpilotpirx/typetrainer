use super::{LessonChoiceEnum, StartLessonRequest};

fn read(wish: &str) -> StartLessonRequest {
    serde_json::from_str(&format!(r#"{{"what":"letters"{wish}}}"#)).unwrap()
}

#[test]
fn either_items_or_a_mix_make_a_lesson() {
    let items = read(r#","items":["b","r"]"#);
    assert!(!items.capitals);
    let both = ["b", "r"].map(str::to_owned).to_vec();
    assert_eq!(items.choice(), Ok(LessonChoiceEnum::Items(both)));

    let mix = read(r#","mix":"all","capitals":true"#);
    assert!(mix.capitals);
    assert_eq!(mix.choice(), Ok(LessonChoiceEnum::Mix("all".to_owned())));

    for wish in ["", r#","items":["b"],"mix":"all""#] {
        assert!(read(wish).choice().unwrap_err().contains("either"));
    }
}
