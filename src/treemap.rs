// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
//! Squarified treemap layout (Bruls, Huizing and van Wijk): weights into
//! rectangles of proportional area inside a unit square, kept as close to
//! square as the weights allow.
//!
//! Pure geometry with no interface or platform dependency, so the same
//! numbers drive whatever draws them: the layout works in 0..1 and the view
//! only scales it to pixels.
//!
//! Weights are sorted with `f64::total_cmp`. Rectangles are returned in input order.

// Ported from PerfScope's TreemapLayout (MIT, Copyright (c) 2026 Dynesshely).
// See NOTICE.md for attribution and license terms.

/// An item to lay out: the key that names it and the weight it takes.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Item {
    /// Stable key the view maps back to its row.
    pub key: String,
    /// Area weight; items at or below zero (or not finite) are skipped.
    pub weight: f64,
}

impl Item {
    /// A weighted item with a stable key.
    pub fn new(key: impl Into<String>, weight: f64) -> Self {
        Self {
            key: key.into(),
            weight,
        }
    }
}

/// A rectangle in the unit square: left, top, width and height in 0..=1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[non_exhaustive]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    /// Area, which is what stays proportional to the weight.
    pub fn area(self) -> f64 {
        self.w * self.h
    }
}

/// A placed item: its key and where it landed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct Placed {
    pub key: String,
    pub rect: Rect,
}

/// Lays the items out in the unit square, returning one rectangle per kept
/// item in the order they were given.
///
/// Items whose weight is not a positive finite number are skipped. When
/// min_weight_ratio is above zero, items below the largest weight times that
/// ratio (clamped to 0..=1) are dropped too, which keeps a sliver from taking
/// a whole pixel.
pub fn squarify(items: &[Item], min_weight_ratio: f64) -> Vec<Placed> {
    let mut kept: Vec<(usize, &Item)> = Vec::with_capacity(items.len());
    let mut max = 0.0_f64;
    for (index, item) in items.iter().enumerate() {
        if item.weight > 0.0 && item.weight.is_finite() {
            max = max.max(item.weight);
            kept.push((index, item));
        }
    }

    if kept.is_empty() {
        return Vec::new();
    }

    if min_weight_ratio > 0.0 {
        let threshold = max * min_weight_ratio.clamp(0.0, 1.0);
        kept.retain(|(_, item)| item.weight >= threshold);
        if kept.is_empty() {
            return Vec::new();
        }
    }

    // Squarified placement is greedy from the largest weight down.
    kept.sort_by(|(_, a), (_, b)| b.weight.total_cmp(&a.weight));

    let total: f64 = kept.iter().map(|(_, item)| item.weight).sum();
    if total <= 0.0 {
        return Vec::new();
    }

    let mut placed: Vec<(usize, Placed)> = Vec::with_capacity(kept.len());
    let mut frame = Bounds::UNIT;
    let mut start = 0;

    while start < kept.len() {
        // The shorter side of what is left decides how thick a row can be.
        let shortest = frame.w.min(frame.h);
        if shortest <= 1e-9 {
            break;
        }

        // Grow the row while adding the next item improves its worst ratio.
        let mut row_weight = 0.0;
        let mut end = start;
        let mut worst_before = f64::INFINITY;
        while end < kept.len() {
            let next = row_weight + kept[end].1.weight;
            let worst = worst_ratio(&kept, start, end + 1, next, total, shortest);
            if end > start && worst > worst_before {
                break;
            }
            worst_before = worst;
            row_weight = next;
            end += 1;
        }

        place_row(
            &kept,
            start,
            end,
            row_weight,
            total,
            shortest,
            &mut frame,
            &mut placed,
        );
        start = end;
    }

    // Back to the caller's order so a view can index by input position.
    placed.sort_by_key(|(index, _)| *index);
    placed.into_iter().map(|(_, item)| item).collect()
}

/// The worst width-to-height ratio in kept[start..end] if they formed one row
/// of row_weight against a shortest-long side.
fn worst_ratio(
    kept: &[(usize, &Item)],
    start: usize,
    end: usize,
    row_weight: f64,
    total: f64,
    shortest: f64,
) -> f64 {
    if row_weight <= 0.0 {
        return f64::INFINITY;
    }

    let row_thickness = (row_weight / total) / shortest;
    let mut min = f64::INFINITY;
    let mut max = 0.0_f64;
    for (_, item) in &kept[start..end] {
        let side = item.weight / row_weight * shortest;
        min = min.min(side);
        max = max.max(side);
    }

    if row_thickness <= 0.0 || min <= 0.0 {
        return f64::INFINITY;
    }

    (max / row_thickness).max(row_thickness / min)
}

/// Lays one row along an edge of the frame and shrinks the frame past it.
#[allow(
    clippy::too_many_arguments,
    reason = "the row's own numbers, the whole, and where it lands"
)]
fn place_row(
    kept: &[(usize, &Item)],
    start: usize,
    end: usize,
    row_weight: f64,
    total: f64,
    shortest: f64,
    frame: &mut Bounds,
    placed: &mut Vec<(usize, Placed)>,
) {
    let row_thickness = (row_weight / total) / shortest;
    // A wider-than-tall frame puts the row down its left edge, stacked
    // vertically; a taller-than-wide one puts it across the top.
    let horizontal = frame.w >= frame.h;

    let mut offset = 0.0;
    for (index, item) in &kept[start..end] {
        let side = item.weight / row_weight * shortest;
        let rect = if horizontal {
            Rect {
                x: frame.x,
                y: frame.y + offset,
                w: row_thickness,
                h: side,
            }
        } else {
            Rect {
                x: frame.x + offset,
                y: frame.y,
                w: side,
                h: row_thickness,
            }
        };
        placed.push((
            *index,
            Placed {
                key: item.key.clone(),
                rect,
            },
        ));
        offset += side;
    }

    if horizontal {
        frame.x += row_thickness;
        frame.w -= row_thickness;
    } else {
        frame.y += row_thickness;
        frame.h -= row_thickness;
    }
}

/// What is left of the unit square while rows are placed.
#[derive(Clone, Copy, Debug)]
struct Bounds {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Bounds {
    const UNIT: Self = Self {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };
}

#[cfg(test)]
mod tests;

use crate::{Palette, theme};
/// A program's colour: one of the interface's series colours, mixed into the
/// surface so that a wall of blocks reads as a calm field. It goes by the
/// row's key, not by its place: the order changes with every sample, and the
/// colours of the whole map would change with it.
pub fn tile_colour(key: &str, palette: &Palette) -> Hsla {
    let series = [
        palette.cpu,
        palette.memory,
        palette.io,
        palette.network,
        palette.gpu,
        palette.accent,
    ];
    // FNV-1a: the same in every run, unlike the standard hasher.
    let hash = key.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let shade = [0.62, 0.72, 0.8][(hash >> 32) as usize % 3];
    theme::mix(
        series[(hash % series.len() as u64) as usize],
        palette.background,
        shade,
    )
}
use gpui_kit::{
    App, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, base::Button, div, hsla, px, relative,
};
/// Keys identify tiles across updates. Return a single title, or separate the
/// title and value with a newline to display a secondary reading.
pub fn treemap(
    items: &[Item],
    selected: Option<&str>,
    palette: Palette,
    describe: impl Fn(&str) -> String,
    select: impl Fn(&str, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let click = std::rc::Rc::new(select);
    div()
        .size_full()
        .relative()
        .children(squarify(items, 0.001).into_iter().map(|tile| {
            let rect = tile.rect;
            let color = tile_colour(&tile.key, &palette);
            let label = describe(&tile.key);
            let mut lines = label.lines();
            let title = lines.next().unwrap_or_default().to_owned();
            let value = lines.next().map(str::to_owned);
            let active = selected == Some(&tile.key);
            let click = click.clone();
            let id = SharedString::from(tile.key.clone());
            Button::new(id)
                .absolute()
                .left(relative(rect.x as f32))
                .top(relative(rect.y as f32))
                .w(relative(rect.w as f32))
                .h(relative(rect.h as f32))
                .overflow_hidden()
                .selected(active)
                .flex_col()
                .gap_0()
                .items_start()
                .justify_start()
                .p(px(4.))
                .whitespace_nowrap()
                .border_1()
                .border_color(if active {
                    palette.accent
                } else {
                    hsla(0., 0., 0., if palette.dark { 0.35 } else { 0.09 })
                })
                .bg(color)
                .hover(move |s| s.bg(color.blend(palette.hover_strong)))
                .accessibility_label(label.clone())
                .child(
                    div()
                        .max_w_full()
                        .flex_shrink_0()
                        .truncate()
                        .text_size(crate::design::typography::body())
                        .text_color(palette.ink)
                        .child(title),
                )
                .children(value.map(|v| {
                    div()
                        .max_w_full()
                        .truncate()
                        .text_size(crate::design::typography::detail())
                        .text_color(palette.ink.opacity(0.72))
                        .child(v)
                }))
                .tooltip(move |w, cx| crate::widgets::tooltip(label.replace('\n', " · "), w, cx))
                .on_click(move |_, w, cx| click(&tile.key, w, cx))
        }))
}
