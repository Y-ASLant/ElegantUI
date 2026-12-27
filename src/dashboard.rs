//! Responsive plot cards and the range picker used by performance and history displays.
use crate::design;
use crate::i18n::labels;
use crate::{
    Palette,
    charts::TimePlot,
    core_grid::{CoreCaption, CoreGrid, core_grid_columns},
};
use gpui_kit::{base::Button, prelude::FluentBuilder as _, *};

/// Position measured plots by their stable key. Changes of column count glide for 260 ms.
pub struct PlotCard {
    key: SharedString,
    title: SharedString,
    detail: SharedString,
    plot: TimePlot,
}
impl PlotCard {
    pub fn new(
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        plot: TimePlot,
    ) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            plot,
            detail: "".into(),
        }
    }
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = detail.into();
        self
    }
}
#[derive(IntoElement)]
pub struct PlotGrid {
    id: ElementId,
    cards: Vec<PlotCard>,
    captions: bool,
}
impl PlotGrid {
    pub fn new(id: impl Into<ElementId>, cards: Vec<PlotCard>) -> Self {
        Self {
            id: id.into(),
            cards,
            captions: true,
        }
    }
    pub fn captions(mut self, show: bool) -> Self {
        self.captions = show;
        self
    }
}
impl RenderOnce for PlotGrid {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let measure = w.use_keyed_state((self.id.clone(), "dimensions"), cx, |_, _| {
            size(px(224.), px(96.))
        });
        let area = *measure.read(cx);
        let previous = w.use_keyed_state((self.id.clone(), "columns"), cx, |_, _| {
            std::cell::Cell::new(0usize)
        });
        let dims = CoreGrid {
            count: self.cards.len(),
            width: f32::from(area.width),
            height: f32::from(area.height),
            caption_width: 131.,
            short_caption_width: 79.,
            plot_width: 52.,
            plot_height: 38.,
            header_height: if self.captions { 22. } else { 0. },
            gap: 6.,
        };
        let layout = core_grid_columns(&dims, previous.read(cx).get());
        previous.read(cx).set(layout.columns);
        let width = dims.card_width(layout.columns).max(1.);
        let height = ((dims.height + dims.gap) / layout.rows as f32 - dims.gap).max(layout.row_min);
        let id = self.id;
        div()
            .id(id.clone())
            .size_full()
            .relative()
            .overflow_y_scroll()
            .child(
                canvas(
                    move |bounds, window, cx| {
                        if *measure.read(cx) != bounds.size {
                            window.defer(cx, move |_, cx| {
                                measure.update(cx, |current, cx| {
                                    *current = bounds.size;
                                    cx.notify();
                                })
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .children(self.cards.into_iter().enumerate().map(|(i, c)| {
                let key = SharedString::from(format!("{id}-{}", c.key));
                let mut glide = |axis: &'static str, to: f32| {
                    px(crate::motion::transition(
                        (ElementId::Name(key.clone()), axis),
                        to,
                        std::time::Duration::from_millis(260),
                        w,
                        cx,
                    ))
                };
                let x = glide("x", (i % layout.columns) as f32 * (width + dims.gap));
                let y = glide("y", (i / layout.columns) as f32 * (height + dims.gap));
                let width = glide("width", width);
                let height = glide("height", height);
                div()
                    .id(key)
                    .absolute()
                    .left(x)
                    .top(y)
                    .w(width)
                    .h(height)
                    .flex()
                    .flex_col()
                    .border_1()
                    .border_color(p.stroke)
                    .rounded(design::radius::control())
                    .overflow_hidden()
                    .when(layout.caption != CoreCaption::Hidden, |box_| {
                        box_.child(
                            div()
                                .h(px(22.))
                                .flex_shrink_0()
                                .flex()
                                .items_center()
                                .justify_between()
                                .px_1()
                                .text_size(design::typography::detail())
                                .child(c.title)
                                .when(layout.caption == CoreCaption::Full, |s| s.child(c.detail)),
                        )
                    })
                    .child(div().flex_1().min_h_0().child(c.plot))
            }))
    }
}

/// Hourly strips for each day of a historical range. Missing samples keep an empty cell.
pub fn activity_map(
    days: &[Vec<Option<f32>>],
    selected: Option<usize>,
    p: Palette,
    select: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> Div {
    let select = std::rc::Rc::new(select);
    div()
        .flex()
        .w_full()
        .gap(design::space::TIGHT)
        .children(days.iter().enumerate().map(|(i, values)| {
            let pick = select.clone();
            Button::new(("day", i))
                .accessibility_label(crate::i18n::interpolate(labels().day, i + 1))
                .flex_1()
                .min_w_0()
                .flex_col()
                .gap(design::space::HAIRLINE)
                .rounded(design::radius::inset())
                .border_1()
                .border_color(if selected == Some(i) {
                    p.accent
                } else {
                    transparent_black()
                })
                .hover(move |s| s.border_color(p.accent))
                .active(move |s| s.bg(p.press).opacity(0.78))
                .selected(selected == Some(i))
                .children(values.iter().map(|value| {
                    div()
                        .w_full()
                        .h(px(5.))
                        .rounded(design::radius::HAIRLINE)
                        .bg(value
                            .filter(|n| n.is_finite())
                            .map_or(p.stroke, |n| p.accent.opacity(0.1 + 0.9 * n.clamp(0., 1.))))
                }))
                .tooltip(move |w, cx| {
                    crate::widgets::tooltip(crate::i18n::interpolate(labels().day, i + 1), w, cx)
                })
                .on_click(move |_, w, cx| pick(i, w, cx))
        }))
}
