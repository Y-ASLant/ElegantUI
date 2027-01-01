//! In-memory pages and navigation for the two downstream data examples.
use elegant_ui::prelude::*;
use std::ops::Range;

pub fn page<T>(mut rows: Vec<T>, reverse: bool, range: Range<usize>) -> (usize, Vec<T>) {
    if reverse {
        rows.reverse();
    }
    let total = rows.len();
    let items = rows
        .into_iter()
        .skip(range.start)
        .take(range.len())
        .collect();
    (total, items)
}

pub fn buttons<V: 'static>(
    cx: &Context<V>,
    start: usize,
    total: usize,
    size: usize,
    load: fn(&mut V, usize, &mut Context<V>),
) -> [Button; 2] {
    let next = start + size;
    [
        Button::new("prev")
            .label("上一页")
            .disabled(start == 0)
            .on_click(
                cx.listener(move |view, _, _, cx| load(view, start.saturating_sub(size), cx)),
            ),
        Button::new("next")
            .label("下一页")
            .disabled(next >= total)
            .on_click(cx.listener(move |view, _, _, cx| load(view, next, cx))),
    ]
}
