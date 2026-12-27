//! Virtualized metric rows, stable selection and sortable headers.
use super::*;
use crate::i18n::labels;
#[path = "grid.rs"]
pub mod grid;
use gpui_kit::base::Button;
#[derive(Clone)]
pub struct Column {
    id: SharedString,
    title: SharedString,
    summary: SharedString,
    width: Pixels,
    heat: Option<Rc<dyn Fn(f64) -> f32>>,
}
impl Column {
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>, width: Pixels) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            width,
            heat: None,
            summary: "".into(),
        }
    }
    /// Opt this column into heat shading. Return an opacity from zero to one.
    pub fn heat_by(mut self, scale: impl Fn(f64) -> f32 + 'static) -> Self {
        self.heat = Some(Rc::new(scale));
        self
    }
    pub fn opacity(&self, value: f64) -> f32 {
        if !value.is_finite() {
            return 0.;
        }
        if let Some(scale) = &self.heat {
            let alpha = scale(value);
            return if alpha.is_finite() {
                alpha.clamp(0., 1.)
            } else {
                0.
            };
        }
        0.
    }
    pub fn summary(mut self, text: impl Into<SharedString>) -> Self {
        self.summary = text.into();
        self
    }
}
#[derive(Clone)]
pub struct CellValue {
    label: SharedString,
    value: f64,
}
impl CellValue {
    pub fn new(label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            label: label.into(),
            value,
        }
    }
}
#[derive(Clone)]
pub struct Row {
    key: SharedString,
    title: SharedString,
    detail: SharedString,
    glyph: SharedString,
    values: Vec<CellValue>,
    group: Option<Hsla>,
}
impl Row {
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            detail: "".into(),
            glyph: "AppIcon".into(),
            values: vec![],
            group: None,
        }
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = text.into();
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = name.into();
        self
    }
    pub fn group(mut self, tone: Hsla) -> Self {
        self.group = Some(tone);
        self
    }
    pub fn cell(mut self, value: CellValue) -> Self {
        self.values.push(value);
        self
    }
    pub fn key(&self) -> &str {
        &self.key
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn value(&self, index: usize) -> Option<f64> {
        self.values.get(index).map(|v| v.value)
    }
}
#[derive(Default, Copy, Clone, PartialEq, Eq)]
pub struct Sort {
    column: usize,
    descending: bool,
}
impl Sort {
    pub fn toggle(&mut self, index: usize) {
        self.descending = if self.column == index {
            !self.descending
        } else {
            index != 0
        };
        self.column = index;
    }
    pub fn sort(&self, rows: &mut [Row]) {
        rows.sort_by(|a, b| self.compare(a, b))
    }
    fn compare(&self, a: &Row, b: &Row) -> std::cmp::Ordering {
        let order = if self.column == 0 {
            a.title.cmp(&b.title)
        } else {
            let key = |r: &Row| r.value(self.column - 1).unwrap_or_default();
            key(a).total_cmp(&key(b))
        };
        if self.descending {
            order.reverse()
        } else {
            order
        }
    }
}
type Activate<V> = Rc<dyn Fn(V, &mut Window, &mut App)>;
/// The first column stretches. Subsequent columns use their explicit widths.
/// Keep the scroll handle and sort order in the caller's model.
#[derive(IntoElement)]
pub struct MetricTable {
    id: SharedString,
    columns: Vec<Column>,
    rows: Rc<[Row]>,
    scroll: UniformListScrollHandle,
    selected: Option<SharedString>,
    sort: Sort,
    on_sort: Option<Activate<usize>>,
    on_select: Option<Activate<SharedString>>,
}
impl MetricTable {
    fn has_summary(&self) -> bool {
        self.columns
            .iter()
            .any(|column| !column.summary.trim().is_empty())
    }

    fn header_height(summary: bool) -> Pixels {
        crate::design::layout::extent(if summary { 52. } else { 30. })
    }

    fn row_height() -> Pixels {
        crate::design::layout::extent(30.)
    }

    /// Height of the shared header, separator and a whole number of body rows.
    pub fn height_for_rows(&self, rows: usize) -> Pixels {
        Self::header_height(self.has_summary())
            + crate::design::space::HAIRLINE
            + Self::row_height() * rows as f32
    }

    pub fn new(
        id: impl Into<SharedString>,
        columns: Vec<Column>,
        rows: impl Into<Rc<[Row]>>,
        scroll: &UniformListScrollHandle,
    ) -> Self {
        Self {
            id: id.into(),
            columns,
            rows: rows.into(),
            scroll: scroll.clone(),
            selected: None,
            sort: Sort::default(),
            on_sort: None,
            on_select: None,
        }
    }
    pub fn selection(
        mut self,
        key: Option<SharedString>,
        select: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.selected = key;
        self.on_select = Some(Rc::new(select));
        self
    }
    pub fn sorting(
        mut self,
        sort: Sort,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.sort = sort;
        self.on_sort = Some(Rc::new(change));
        self
    }
}
impl RenderOnce for MetricTable {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let summaries = self.has_summary();
        let columns = self.columns;
        let inset = crate::design::space::scaled(crate::design::space::RELATED);
        let row_height = Self::row_height();
        let header_height = Self::header_height(summaries);
        let header = div()
            .flex()
            .pr(px(scrollbar::SIZE))
            .border_b_1()
            .border_color(p.stroke)
            .children(columns.iter().enumerate().map(|(index, col)| {
                let sort = self.on_sort.clone();
                let sorted = sort.is_some() && self.sort.column == index;
                Button::new(col.id.clone())
                    .line_height(theme::line_height())
                    .h(header_height)
                    .debug_selector(move || format!("metric-header-{index}"))
                    .flex_col()
                    .gap_0()
                    .px(inset)
                    .rounded(crate::design::radius::control())
                    .disabled(sort.is_none())
                    .when(sort.is_some(), |b| {
                        b.hover(move |d| d.bg(p.hover))
                            .active(move |d| d.bg(p.press))
                            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                    })
                    .when(index == 0, |b| b.flex_1().min_w_0().items_start())
                    .when(index > 0, |b| b.w(col.width).items_end().flex_shrink_0())
                    .when(summaries, |button| {
                        button.child(
                            div()
                                .h(crate::design::layout::extent(22.))
                                .max_w_full()
                                .truncate()
                                .text_size(crate::design::typography::subtitle())
                                .child(col.summary.clone()),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .min_w_0()
                            .max_w_full()
                            .items_center()
                            .gap(crate::design::space::COMPACT)
                            .text_color(p.muted)
                            .text_size(crate::design::typography::caption())
                            .child(div().min_w_0().truncate().child(col.title.clone()))
                            .when(sorted, |d| {
                                d.child(
                                    icon(
                                        if self.sort.descending {
                                            "ChevronDown"
                                        } else {
                                            "ChevronUp"
                                        },
                                        p.accent,
                                    )
                                    .size(crate::design::glyph::SMALL)
                                    .flex_shrink_0(),
                                )
                            }),
                    )
                    .on_click(move |_, w, cx| {
                        if let Some(f) = &sort {
                            f(index, w, cx)
                        }
                    })
            }));
        let rows = self.rows;
        let empty = rows.is_empty();
        let handle = self.scroll.0.borrow().base_handle.clone();
        let body = uniform_list("body", rows.len(), move |range, _, _| {
            range
                .map(|i| {
                    let r = &rows[i];
                    let key = r.key.clone();
                    let chosen = self.selected.as_ref() == Some(&key);
                    let click = self.on_select.clone();
                    Button::new(key.clone())
                        .line_height(theme::line_height())
                        .relative()
                        .w_full()
                        .h(row_height)
                        .debug_selector(move || format!("metric-row-{i}"))
                        .gap_0()
                        .justify_start()
                        .rounded(crate::design::radius::inset())
                        .pr(px(scrollbar::SIZE))
                        .selected(chosen)
                        .map(|d| {
                            widgets::row_highlight(
                                d,
                                p,
                                chosen,
                                r.group.map(|color| color.opacity(0.09)),
                            )
                        })
                        .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap(inset)
                                .px(inset)
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(icon(&r.glyph, r.group.unwrap_or(p.accent)))
                                .child(r.title.clone())
                                .when(!r.detail.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(p.faint)
                                            .child(r.detail.clone()),
                                    )
                                }),
                        )
                        .children(columns.iter().skip(1).zip(&r.values).map(|(c, v)| {
                            let heat = if r.group.is_some() {
                                0.
                            } else {
                                c.opacity(v.value)
                            };
                            div()
                                .w(c.width)
                                .h_full()
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_end()
                                .font_features(crate::theme::tabular())
                                .px(inset)
                                .bg(p.heat.opacity(heat))
                                .text_color(if v.value == 0. || r.group.is_some() {
                                    p.faint
                                } else {
                                    p.ink
                                })
                                .child(v.label.clone())
                        }))
                        .on_click(move |_, w, cx| {
                            if let Some(f) = &click {
                                f(key.clone(), w, cx)
                            }
                        })
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .size_full();
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(header)
            .child(div().relative().flex_1().min_h_0().when_else(
                empty,
                |d| {
                    d.flex()
                        .items_center()
                        .justify_center()
                        .text_color(p.muted)
                        .child(labels().no_matches)
                },
                |d| {
                    d.child(body)
                        .child(scrollbar::scrollbar("vertical", &handle, p.dark))
                },
            ))
    }
}

#[cfg(test)]
mod tests {
    use super::{CellValue, Row, Sort};
    #[test]
    fn numeric_sort_does_not_compare_the_formatted_units() {
        let mut rows = [
            Row::new("a", "A").cell(CellValue::new("900 KB", 900.)),
            Row::new("b", "B").cell(CellValue::new("1 MB", 1024.)),
        ];
        let mut order = Sort::default();
        order.toggle(1);
        order.sort(&mut rows);
        assert_eq!(rows[0].key(), "b");
        order.toggle(1);
        order.sort(&mut rows);
        assert_eq!(rows[0].key(), "a");
    }
}
