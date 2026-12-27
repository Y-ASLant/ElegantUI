//! Reusable settings, onboarding, rules and processor selection views.
use super::*;
use crate::design;
#[cfg(feature = "models")]
pub use crate::domain::{CorePicker, Rule, RuleEditor};
use crate::i18n::labels;
use gpui_kit::base::Button;

#[derive(Clone)]
pub struct Step {
    title: SharedString,
    body: SharedString,
    glyph: SharedString,
}
impl Step {
    pub fn new(
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
        glyph: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            body: body.into(),
            glyph: glyph.into(),
        }
    }
}
/// A controlled flow. An empty next index means the last page was accepted.
pub fn wizard(
    steps: &[Step],
    index: usize,
    p: Palette,
    cx: &App,
    change: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
) -> Div {
    let change = Rc::new(change);
    let Some(current) = steps.get(index) else {
        return div();
    };
    let next = (index + 1 < steps.len()).then_some(index + 1);
    let previous = change.clone();
    let content = div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .child(icon(&current.glyph, p.accent).size(px(40.)))
        .child(layout::heading(p, current.title.clone()))
        .child(div().text_color(p.muted).child(current.body.clone()));
    div()
        .flex()
        .flex_col()
        .gap_4()
        .child(div().h(px(152.)).overflow_hidden().child(layout::page(
            ("step", index),
            1.,
            layout::Placement::Top,
            content,
            cx,
        )))
        .child(
            div()
                .flex()
                .justify_center()
                .gap_2()
                .children(steps.iter().enumerate().map(|(i, s)| {
                    let target = change.clone();
                    Button::new(("to", i))
                        .size_5()
                        .accessibility_label(s.title.clone())
                        .child(
                            div()
                                .rounded_full()
                                .h(px(6.))
                                .w(px(if i == index { 18. } else { 6. }))
                                .bg(if i == index {
                                    p.accent
                                } else {
                                    p.stroke_strong
                                }),
                        )
                        .on_click(move |_, w, cx| target(Some(i), w, cx))
                })),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .child(
                    action("previous", labels().previous, p, false)
                        .debug_selector(|| "wizard-back".into())
                        .inert_dimmed(index == 0)
                        .on_click(move |_, w, cx| previous(index.checked_sub(1), w, cx)),
                )
                .child(
                    action(
                        "next",
                        if next.is_some() {
                            labels().next
                        } else {
                            labels().done
                        },
                        p,
                        true,
                    )
                    .debug_selector(|| "wizard-next".into())
                    .on_click(move |_, w, cx| change(next, w, cx)),
                ),
        )
}

pub fn action(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    p: Palette,
    primary: bool,
) -> Button {
    crate::component::Button::new(id)
        .label(label)
        .variant(if primary { Tone::Accent } else { Tone::Plain })
        .build(p)
}

/// A list of section titles linked to the scroll position of content cards.
#[derive(Default)]
pub struct SectionRail {
    scroll: ScrollHandle,
    glide: Cell<Option<(Pixels, Pixels, Instant)>>,
}
impl SectionRail {
    pub fn current(&self, count: usize) -> usize {
        let top = self.scroll.bounds().top();
        let offset = self.scroll.offset().y;
        if offset < px(0.) && -offset >= self.scroll.max_offset().y - px(0.5) {
            return count.saturating_sub(1);
        }
        (0..count)
            .rev()
            .find(|i| {
                self.scroll
                    .bounds_for_item(*i)
                    .is_some_and(|b| b.top() + offset <= top + px(0.5))
            })
            .unwrap_or(0)
    }
    pub fn jump(&self, index: usize, reduce: bool) {
        let Some(bounds) = self.scroll.bounds_for_item(index) else {
            return;
        };
        let y =
            (self.scroll.bounds().top() - bounds.top()).clamp(-self.scroll.max_offset().y, px(0.));
        if reduce {
            self.glide.set(None);
            self.scroll.set_offset(point(px(0.), y));
        } else {
            self.glide
                .set(Some((self.scroll.offset().y, y, Instant::now())));
        }
    }
    pub fn view(
        self: &Rc<Self>,
        sections: Vec<(SharedString, AnyElement)>,
        w: &mut Window,
        cx: &App,
    ) -> Div {
        let p = Palette::current(cx);
        if let Some((start, end, at)) = self.glide.get() {
            let t = if cx.reduce_motion() {
                1.
            } else {
                (at.elapsed().as_secs_f32() / 0.25).min(1.)
            };
            self.scroll
                .set_offset(point(px(0.), start + (end - start) * theme::ease_move(t)));
            if t >= 1. {
                self.glide.set(None);
            } else {
                crate::motion::request_frame(w, cx);
            }
        }
        let active = self.current(sections.len());
        let rail = div()
            .flex()
            .flex_col()
            .gap(design::navigation::GAP)
            .w(px(126.))
            .children(sections.iter().enumerate().map(|(i, (title, _))| {
                let rail = self.clone();
                Button::new(title.clone())
                    .line_height(theme::line_height())
                    .h(design::navigation::ROW)
                    .w_full()
                    .rounded(design::radius::control())
                    .px(design::navigation::INSET)
                    .justify_start()
                    .relative()
                    .selected(i == active)
                    .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                    .when_else(
                        i == active,
                        |b| {
                            b.bg(p.hover_strong)
                                .child(widgets::selection_mark(p.accent))
                        },
                        |b| {
                            b.hover(move |s| s.bg(p.hover))
                                .active(move |s| s.bg(p.press))
                        },
                    )
                    .child(div().min_w_0().truncate().child(title.clone()))
                    .on_click(move |_, w, cx| {
                        rail.jump(i, cx.reduce_motion());
                        w.refresh();
                    })
            }));
        let state = self.clone();
        div().flex().size_full().gap_4().child(rail).child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .id("sections")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&self.scroll)
                        .on_scroll(move |_, _, _| state.glide.set(None))
                        .children(sections.into_iter().map(|(title, body)| {
                            div()
                                .pr_4()
                                .pb_4()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .child(layout::heading(p, title))
                                .child(body)
                        })),
                )
                .child(scrollbar::scrollbar(
                    "sections-scroll",
                    &self.scroll,
                    p.dark,
                )),
        )
    }
}
