//! Source shared by the live inspector, the exported view and reference pages.
//! The exporter substitutes typed builder calls and owned callback settings.
use super::super::locale::english as gallery_english;
use super::ui;
use super::{Configure, ConfigureItem, Props, View};
use ui::prelude::*;

macro_rules! sample_text {
    ($zh:literal, $en:literal $(,)?) => {
        if gallery_english() { $en } else { $zh }
    };
}

#[path = "samples/forms.rs"]
mod forms;
pub(super) use forms::*;
#[path = "samples/navigation.rs"]
mod navigation;
pub(super) use navigation::*;
#[path = "samples/overlays.rs"]
mod overlays;
pub(super) use overlays::*;
#[path = "samples/data.rs"]
mod data;
pub(super) use data::*;
#[path = "samples/delegates.rs"]
mod delegates;
pub(super) use delegates::*;
#[path = "samples/controls.rs"]
mod controls;
pub(super) use controls::*;
#[path = "samples/menus.rs"]
mod menus;
pub(super) use menus::*;
#[path = "samples/charts.rs"]
mod charts;
pub(super) use charts::*;
#[path = "samples/grids.rs"]
mod grids;
pub(super) use grids::*;
#[path = "samples/interactions.rs"]
mod interactions;
pub(super) use interactions::*;

pub(super) const SOURCE: &str = concat!(
    include_str!("samples/forms.rs"),
    include_str!("samples/navigation.rs"),
    include_str!("samples/overlays.rs"),
    include_str!("samples/data.rs"),
    include_str!("samples/delegates.rs"),
    include_str!("samples/controls.rs"),
    include_str!("samples/menus.rs"),
    include_str!("samples/charts.rs"),
    include_str!("samples/grids.rs"),
    include_str!("samples/interactions.rs"),
);

// Only bundled source is processed. After choosing the language, the exporter
// inserts escaped property values verbatim. This keeps copied code independent
// of the Gallery translator and avoids interpreting user text as a marker.
fn literal(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    let mut escaped = false;
    for (offset, ch) in input.strip_prefix('"')?.char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            return Some(input.split_at(offset + 2));
        }
    }
    None
}

fn translated(mut input: &str, english: bool) -> Option<String> {
    let mut result = String::with_capacity(input.len());
    while let Some((offset, marker)) = ["sample_text!(", "local_fmt!("]
        .into_iter()
        .filter_map(|marker| input.find(marker).map(|offset| (offset, marker)))
        .min_by_key(|(offset, _)| *offset)
    {
        result.push_str(&input[..offset]);
        let (zh, tail) = literal(&input[offset + marker.len()..])?;
        let (en, tail) = literal(tail.trim_start().strip_prefix(',')?)?;
        if marker == "local_fmt!(" {
            result.push_str("format!(");
            input = tail;
        } else {
            input = tail
                .trim_start()
                .trim_start_matches(',')
                .trim_start()
                .strip_prefix(')')?;
        }
        result.push_str(if english { en } else { zh });
    }
    result.push_str(input);
    Some(result)
}

pub(super) fn source() -> Option<&'static str> {
    use std::sync::LazyLock;
    static ZH: LazyLock<Option<String>> = LazyLock::new(|| translated(SOURCE, false));
    static EN: LazyLock<Option<String>> = LazyLock::new(|| translated(SOURCE, true));
    if gallery_english() {
        EN.as_deref()
    } else {
        ZH.as_deref()
    }
}
