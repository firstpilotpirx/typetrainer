use super::{LayoutEnum, LayoutRequest};

#[test]
fn a_call_without_a_layout_means_qwerty() {
    assert_eq!(LayoutRequest::meant(None), LayoutEnum::Qwerty);
    let named = serde_json::from_str(r#""dvorak""#).unwrap();
    assert_eq!(LayoutRequest::meant(Some(named)), LayoutEnum::Dvorak);
}

#[test]
fn an_unknown_layout_is_refused() {
    assert!(serde_json::from_str::<LayoutRequest>(r#""workman""#).is_err());
}
