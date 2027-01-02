use super::{LayoutEnum, LetterLayoutResponse};

#[test]
fn every_layout_is_told_by_its_name() {
    for layout in LayoutEnum::ALL {
        let told = serde_json::to_value(LetterLayoutResponse::from(layout)).unwrap();

        assert_eq!(told, layout.name());
    }
}
