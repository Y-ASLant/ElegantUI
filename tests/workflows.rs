//! Compile the public signatures once for each controlled value type.
use elegant_ui::prelude::*;

#[test]
fn workflow_controls_share_the_public_builder_contract() {
    fn component<C: Sizable + Disableable + OnChange<Value = T>, T: ?Sized>() {}
    component::<TreeSelect, [SharedString]>();
    component::<Cascader, [SharedString]>();
    component::<TransferList, [SharedString]>();
    component::<PropertyGrid, Property>();
    component::<DataGrid, [CellEdit]>();
    component::<DateTimePicker, DatePickerEvent>();
    component::<MaskedInput, SharedString>();
    component::<NumberInput, Option<f64>>();
    component::<FileDropZone, [std::path::PathBuf]>();
    component::<AutoComplete, SharedString>();
    component::<Tour, Option<usize>>();
    component::<Timeline, [SharedString]>();
}

#[test]
fn old_theme_files_get_the_default_tokens_and_new_ones_round_trip() {
    let style: ThemeStyle = serde_json::from_str(r#"{"radius":7,"speed":"fast"}"#).unwrap();
    assert_eq!(style.tokens, FluentTokens::default());
    let mut updated = style;
    updated.tokens.material = Material::Acrylic;
    updated.tokens.elevation = 75;
    let bytes = serde_json::to_vec(&updated).unwrap();
    assert_eq!(updated, serde_json::from_slice(&bytes).unwrap());
}
