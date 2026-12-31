//! Built-in labels for ElegantUI controls and accessibility.
//!
//! The active locale is shared with GPUI Kit. Explicit labels provided by a
//! host take precedence. Unknown languages fall back to English.
use gpui_kit::App;
use std::sync::OnceLock;

/// Update Kit and ElegantUI together. Call on the UI thread.
pub fn set_locale(locale: &str, cx: &mut App) {
    gpui_kit::component::set_locale(locale);
    gpui_kit::base::LayoutDirection::from_locale(locale).set_global(cx);
    cx.refresh_windows();
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Labels<'a> {
    pub copy: &'a str,
    pub paste: &'a str,
    pub select_all: &'a str,
    pub clear_selection: &'a str,
    pub cut: &'a str,
    pub on: &'a str,
    pub off: &'a str,
    pub close: &'a str,
    pub cancel: &'a str,
    pub chart: &'a str,
    pub no_data: &'a str,
    pub select: &'a str,
    pub no_items: &'a str,
    pub search_list: &'a str,
    pub search_commands: &'a str,
    pub command_palette: &'a str,
    pub no_commands: &'a str,
    pub options_for: &'a str,
    pub previous_page: &'a str,
    pub next_page: &'a str,
    pub pagination: &'a str,
    pub page: &'a str,
    pub go_to_page: &'a str,
    pub avatar: &'a str,
    pub empty: &'a str,
    pub loading: &'a str,
    pub code_editor: &'a str,
    pub search_options: &'a str,
    pub no_options: &'a str,
    pub remove: &'a str,
    pub dismiss_alert: &'a str,
    pub progress: &'a str,
    pub slider: &'a str,
    pub verification_code: &'a str,
    pub choose_color: &'a str,
    pub color_palette: &'a str,
    pub hue: &'a str,
    pub saturation: &'a str,
    pub lightness: &'a str,
    pub alpha: &'a str,
    pub more: &'a str,
    pub search: &'a str,
    pub carousel: &'a str,
    pub previous_slide: &'a str,
    pub next_slide: &'a str,
    pub slide: &'a str,
    pub shortcut_conflict: &'a str,
    pub shortcut_missing: &'a str,
    pub shortcut_order: &'a str,
    pub shortcut_lock: &'a str,
    pub shortcut_multiple: &'a str,
    pub shortcut_unsupported: &'a str,
    pub shortcut_prompt: &'a str,
    pub unset: &'a str,
    pub record_shortcut: &'a str,
    pub move_up: &'a str,
    pub move_down: &'a str,
    pub day: &'a str,
    pub search_fonts: &'a str,
    pub no_matches: &'a str,
    pub font_sample: &'a str,
    pub font_preview: &'a str,
    pub font_preview_apply: &'a str,
    pub copy_field: &'a str,
    pub copy_value: &'a str,
    pub name: &'a str,
    pub expand: &'a str,
    pub collapse: &'a str,
    pub previous: &'a str,
    pub next: &'a str,
    pub done: &'a str,
    pub space: &'a str,
    pub outside_grid: &'a str,
    pub settings: &'a str,
    pub refresh: &'a str,
    pub add: &'a str,
    pub filter: &'a str,
    pub sort_ascending: &'a str,
    pub sort_descending: &'a str,
    pub favorite: &'a str,
    pub menu: &'a str,
    pub list: &'a str,
    pub grid: &'a str,
    pub pause: &'a str,
    pub play: &'a str,
    pub action: &'a str,
    pub no_settings: &'a str,
    pub required: &'a str,
    pub splitter: &'a str,
    pub splitter_keys: &'a str,
}

fn for_locale(locale: &str) -> &'static Labels<'static> {
    static ZH: OnceLock<Labels<'static>> = OnceLock::new();
    static EN: OnceLock<Labels<'static>> = OnceLock::new();
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    if language.eq_ignore_ascii_case("zh") {
        ZH.get_or_init(|| {
            serde_json::from_str(include_str!("../resources/locales/zh-CN.json"))
                .expect("bundled Chinese strings")
        })
    } else {
        EN.get_or_init(|| {
            serde_json::from_str(include_str!("../resources/locales/en.json"))
                .expect("bundled English strings")
        })
    }
}

pub(crate) fn labels() -> &'static Labels<'static> {
    for_locale(&gpui_kit::component::locale())
}
/// Prefer the host's explicit action name. Never expose asset identifiers
/// as the spoken fallback for an unnamed icon.
pub(crate) fn icon_label(glyph: Option<&str>) -> gpui_kit::SharedString {
    let l = labels();
    match glyph.unwrap_or_default() {
        "SettingsIcon" | "AdvancedIcon" => l.settings,
        "RefreshIcon" => l.refresh,
        "PlusIcon" => l.add,
        "FilterIcon" => l.filter,
        "SortAscendingIcon" => l.sort_ascending,
        "SortDescendingIcon" => l.sort_descending,
        "StarIcon" | "StarFilledIcon" => l.favorite,
        "MenuIcon" => l.menu,
        "ListIcon" => l.list,
        "AppsIcon" => l.grid,
        "PauseIcon" => l.pause,
        "PlayIcon" => l.play,
        "CloseIcon" | "DismissIcon" => l.close,
        "CheckIcon" => l.done,
        "CopyIcon" => l.copy,
        "SearchIcon" => l.search,
        "MoreIcon" => l.more,
        "ChevronDown" => l.expand,
        "ChevronUp" => l.collapse,
        _ => l.action,
    }
    .into()
}

pub(crate) fn interpolate(template: &str, value: impl std::fmt::Display) -> String {
    template.replacen("{}", &value.to_string(), 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn locale_variants_and_fallback() {
        assert_eq!(for_locale("zh-CN").close, "关闭");
        assert_eq!(for_locale("ZH_hans").search, for_locale("zh").search);
        assert_eq!(for_locale("en-US").close, "Close");
        assert_eq!(for_locale("und").close, for_locale("en").close);
        assert_eq!(interpolate(for_locale("en").page, 2), "Page 2");
    }

    #[test]
    fn translations_have_matching_parameters() {
        let read = |data: &str| {
            serde_json::from_str::<std::collections::BTreeMap<String, String>>(data).unwrap()
        };
        let zh = read(include_str!("../resources/locales/zh-CN.json"));
        let en = read(include_str!("../resources/locales/en.json"));
        assert!(zh.keys().eq(en.keys()));
        for (key, text) in zh {
            assert!(!en[&key].is_empty() && !text.is_empty());
            assert_eq!(
                text.matches("{}").count(),
                en[&key].matches("{}").count(),
                "{key}"
            );
        }
    }
}
