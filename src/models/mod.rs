//! Optional application models and demo-specific views.
//!
//! This adapter uses only ElegantUI's public API. The standalone Gallery
//! includes this module itself unless the host requested the compatibility
//! feature, so building the library never needs the Gallery.
pub mod cores;
pub mod domain;
pub mod featured;
pub mod heat;
pub mod history;
pub mod kernel_fade;
pub mod monitor;
pub mod rate_scale;
pub mod stage;
pub mod value_format;

// The models feature is also used without the Gallery. Read the host
// language without coupling optional views to the demo's locale module.
fn caption(zh: &'static str, en: &'static str) -> &'static str {
    if gpui_kit::component::locale()
        .split(['-', '_'])
        .next()
        .is_some_and(|language| language.eq_ignore_ascii_case("zh"))
    {
        zh
    } else {
        en
    }
}
