//! Controlled, keyed choices. Only the cursor, focus and popup placement are retained.
use super::*;
use crate::design;
use crate::i18n::labels;
use std::{cell::Cell, time::Instant};

struct Popup {
    focus: FocusHandle,
    bounds: Cell<Bounds<Pixels>>,
    active: Option<SharedString>,
    opened: Option<(Instant, f32)>,
    leaving: Option<(Instant, f32)>,
    scroll: UniformListScrollHandle,
}
impl Popup {
    fn fraction(&self, now: Instant) -> f32 {
        if let Some((t, from)) = self.opened {
            from + (1. - from)
                * theme::ease_out(
                    (now.saturating_duration_since(t).as_secs_f32()
                        / crate::motion::duration(design::timing::CONTROL).as_secs_f32())
                    .min(1.),
                )
        } else if let Some((t, from)) = self.leaving {
            from * (1.
                - now.saturating_duration_since(t).as_secs_f32()
                    / crate::motion::duration(design::timing::FAST).as_secs_f32())
            .max(0.)
        } else {
            0.
        }
    }
    fn begin(&mut self, now: Instant, reduced: bool) {
        let from = if reduced { 1. } else { self.fraction(now) };
        self.opened = Some((now, from));
        self.leaving = None;
    }
    fn close(&mut self, cx: &mut Context<Self>) {
        if self.opened.is_none() {
            return;
        }
        let now = cx.background_executor().now();
        self.leaving = (!cx.reduce_motion()).then(|| (now, self.fraction(now)));
        self.opened = None;
        self.active = None;
        cx.notify();
    }
}
#[derive(Clone)]
struct Choice {
    key: SharedString,
    label: SharedString,
}

/// Supply a distinct key for each option. Reordering or translating the labels does
/// not change the value delivered by on_change.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    label: SharedString,
    placeholder: SharedString,
    items: Vec<Choice>,
    selected: Option<SharedString>,
    compact: bool,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    on_change: Option<Callback<SharedString>>,
}
impl Select {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "".into(),
            placeholder: labels().select.into(),
            items: vec![],
            selected: None,
            compact: false,
            size: ControlSize::Medium,
            disabled: false,
            on_change: None,
        }
    }
    pub fn item(mut self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.items.push(Choice {
            key: key.into(),
            label: label.into(),
        });
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        for item in items {
            let label = item.into();
            self.items.push(Choice {
                key: label.clone(),
                label,
            });
        }
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn placeholder(mut self, label: impl Into<SharedString>) -> Self {
        self.placeholder = label.into();
        self
    }
    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(change));
        self
    }
}

#[derive(Clone)]
struct List {
    state: Entity<Popup>,
    items: Rc<[Choice]>,
    selected: Option<SharedString>,
    change: Option<Callback<SharedString>>,
}
impl List {
    fn active(&self, cx: &App) -> usize {
        let popup = self.state.read(cx);
        popup
            .active
            .as_ref()
            .or(self.selected.as_ref())
            .and_then(|key| self.items.iter().position(|i| &i.key == key))
            .unwrap_or(0)
    }
    fn open(&self, visible: bool, w: &mut Window, cx: &mut App) {
        let index = self.active(cx);
        self.state.update(cx, |popup, cx| {
            if visible && !self.items.is_empty() {
                popup.active = Some(self.items[index].key.clone());
                popup.begin(cx.background_executor().now(), cx.reduce_motion());
                popup.focus.focus(w, cx);
                popup.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
                cx.notify();
            } else {
                popup.close(cx);
            }
        });
    }
    fn choose(&self, index: usize, w: &mut Window, cx: &mut App) {
        let Some(item) = self.items.get(index) else {
            return;
        };
        self.state.read(cx).focus.clone().focus(w, cx);
        self.open(false, w, cx);
        if self.selected.as_ref() != Some(&item.key)
            && let Some(change) = &self.change
        {
            change(&item.key, w, cx);
        }
    }
    fn key(&self, key: &str, w: &mut Window, cx: &mut App) {
        if self.state.read(cx).opened.is_none() || self.items.is_empty() {
            return;
        }
        let i = self.active(cx);
        let last = self.items.len() - 1;
        let next = match key {
            "home" => 0,
            "end" => last,
            "up" => i.saturating_sub(1),
            "down" => (i + 1).min(last),
            "escape" => {
                self.open(false, w, cx);
                cx.stop_propagation();
                return;
            }
            "tab" => {
                self.open(false, w, cx);
                return;
            }
            _ => return,
        };
        self.state.update(cx, |s, cx| {
            s.active = Some(self.items[next].key.clone());
            s.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
            cx.notify();
        });
        cx.stop_propagation();
    }
    fn flyout(
        &self,
        w: &Window,
        cx: &App,
        p: Palette,
        row: Pixels,
        label_width: Pixels,
    ) -> Option<AnyElement> {
        let state = self.state.read(cx);
        let interactive = state.opened.is_some();
        let fraction = if cx.reduce_motion() {
            f32::from(interactive)
        } else {
            state.fraction(cx.background_executor().now())
        };
        if !interactive && fraction <= 0. {
            return None;
        }
        if !interactive || fraction < 1. {
            crate::motion::request_frame(w, cx);
        }
        let layout = widgets::OptionLayout::new(row, cx);
        let bounds = state.bounds.get();
        let vp = w.viewport_size();
        let room_above = bounds.top() - px(12.);
        let room_below = vp.height - bounds.bottom() - px(12.);
        let frame = (layout.inset + layout.border) * 2.;
        let wanted = layout.height(self.items.len());
        let above = room_below < wanted && room_above > room_below;
        let h = wanted
            .min(if above { room_above } else { room_below })
            .min(layout.height(9))
            .max(px(12.));
        let gutter = if wanted > h {
            px(crate::scrollbar::SIZE)
        } else {
            px(0.)
        };
        let width = bounds
            .size
            .width
            .max(label_width + layout.padding * 2. + frame + gutter)
            .min((vp.width - px(16.)).max(px(1.)));
        let anchor = if layout.rtl {
            bounds.right() - width
        } else {
            bounds.left()
        };
        let left = anchor.min(vp.width - width - px(8.)).max(px(8.));
        let clip = h * fraction;
        let top = if above {
            bounds.top() - px(4.) - clip
        } else {
            bounds.bottom() + px(4.)
        };
        let active = self.active(cx);
        let list = self.clone();
        let rows = uniform_list("options", self.items.len(), move |range, _, _| {
            range
                .map(|i| {
                    let choice = &list.items[i];
                    let selected = list.selected.as_ref() == Some(&choice.key);
                    let owner = list.clone();
                    let cursor = list.state.clone();
                    let key = choice.key.clone();
                    div()
                        .id(key.clone())
                        .w_full()
                        .role(Role::ListBoxOption)
                        .aria_label(choice.label.clone())
                        .aria_position_in_set(i + 1)
                        .aria_size_of_set(list.items.len())
                        .aria_selected(selected)
                        .h(layout.pitch)
                        .flex()
                        .items_center()
                        .child(
                            layout
                                .face(p, selected, i == active)
                                .debug_selector(move || format!("choice-face-{i}"))
                                .child(div().min_w_0().truncate().child(choice.label.clone())),
                        )
                        .when(interactive, |d| {
                            d.on_mouse_move(move |_, _, cx| {
                                if cursor.read(cx).active.as_ref() != Some(&key) {
                                    cursor.update(cx, |s, cx| {
                                        s.active = Some(key.clone());
                                        cx.notify()
                                    });
                                }
                            })
                            .on_click(move |_, w, cx| owner.choose(i, w, cx))
                        })
                })
                .collect()
        })
        .track_scroll(&state.scroll)
        .size_full();
        let body = div()
            .debug_selector(|| "choice-body".into())
            .absolute()
            .left(left)
            .top(top)
            .w(width)
            .h(clip)
            .overflow_hidden()
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(h)
                    .when(above, |d| d.mt(clip - h))
                    .occlude()
                    .rounded(design::radius::surface())
                    .bg(widgets::solid(p.flyout))
                    .border(layout.border)
                    .border_color(p.stroke_strong)
                    .py(layout.vertical)
                    .pl(layout.inset)
                    .pr(layout.inset + gutter)
                    .text_size(design::typography::body())
                    .text_color(p.ink)
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .child(rows)
                    .when(wanted > h, |d| {
                        d.child(crate::scrollbar::scrollbar(
                            "choices-scroll",
                            &state.scroll.0.borrow().base_handle,
                            p.dark,
                        ))
                    }),
            );
        let outside = self.clone();
        let layer = div()
            .id("choice-layer")
            .w(vp.width)
            .h(vp.height)
            .when(interactive, |d| {
                d.occlude()
                    .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                        outside.open(false, w, cx);
                        cx.stop_propagation();
                    })
            })
            .child(body);
        Some(
            deferred(anchored().position(Point::default()).child(layer))
                .with_priority(base::layer_priority(base::POPUP_PRIORITY + 2))
                .into_any_element(),
        )
    }
}
impl RenderOnce for Select {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let state = w.use_keyed_state((self.id.clone(), "choices"), cx, |_, cx| Popup {
            focus: cx.focus_handle().tab_stop(true),
            bounds: Cell::default(),
            active: None,
            opened: None,
            leaving: None,
            scroll: Default::default(),
        });
        let disabled = self.disabled || self.items.is_empty();
        let selected = self
            .items
            .iter()
            .find(|i| Some(&i.key) == self.selected.as_ref());
        let text = selected
            .map(|i| i.label.clone())
            .unwrap_or(self.placeholder);
        let color = if selected.is_none() { p.muted } else { p.ink };
        // Reserve the widest option without building one hidden element per row.
        // A large virtual list has a stable viewport instead of shaping every label.
        let label_width = if self.items.len() > 128 {
            px(160.)
        } else {
            self.items
                .iter()
                .map(|i| &i.label)
                .chain(std::iter::once(&text))
                .map(|s| theme::text_width(s, design::typography::body(), w, cx).ceil())
                .max()
                .unwrap_or_default()
        };
        let list = List {
            state: state.clone(),
            items: self.items.into(),
            selected: self.selected,
            change: self.on_change,
        };
        let open = !disabled && state.read(cx).opened.is_some();
        if disabled && state.read(cx).opened.is_some() {
            state.update(cx, |s, cx| s.close(cx));
        }
        let response = action::Response::sample(&self.id, disabled, w, cx);
        let rest = if self.compact {
            transparent_black()
        } else {
            p.control_face
        };
        let bg = theme::mix(
            rest,
            p.control_hover,
            if open { 1. } else { response.hover },
        );
        let popup = if disabled {
            None
        } else {
            list.flyout(w, cx, p, height(self.size), label_width)
        };
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let trigger = list.clone();
        let keyboard = list.clone();
        let confirm = list.clone();
        let focus = state.read(cx).focus.clone();
        let name = if self.label.is_empty() {
            text.clone()
        } else {
            self.label
        };
        div()
            .id((self.id.clone(), "select-shell"))
            .capture_key_down(move |ev, w, cx| keyboard.key(&ev.keystroke.key, w, cx))
            .child(
                base::Select::new(self.id)
                    .focus_handle(&focus)
                    .open(open)
                    .disabled(disabled)
                    .accessibility_label(name)
                    .accessibility_value(text.clone())
                    .on_open_change(move |open, w, cx| list.open(open, w, cx))
                    .on_confirm(move |w, cx| confirm.choose(confirm.active(cx), w, cx))
                    .child(
                        div()
                            .id("trigger")
                            .map(|d| response.bind(d))
                            .bg(bg)
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .when(rtl, |d| d.flex_row_reverse())
                            .border(crate::design::border_width())
                            .line_height(theme::line_height())
                            .debug_selector(|| "select-trigger".into())
                            .rounded(design::radius::control())
                            .text_size(design::typography::body())
                            .text_color(color)
                            .when_else(
                                self.compact,
                                |d| {
                                    d.min_w_0()
                                        .h(design::enlarged(px(18.)))
                                        .pl(crate::design::space::scaled(design::space::COMPACT))
                                        .pr(crate::design::space::scaled(design::space::TIGHT))
                                        .gap(crate::design::space::scaled(design::space::TIGHT))
                                        .border_color(transparent_black())
                                },
                                |d| {
                                    d.h(height(self.size))
                                        .pl(design::space::inside(design::space::CONTROL))
                                        .pr(crate::design::space::scaled(design::space::FIELD))
                                        .gap(crate::design::space::scaled(design::space::FIELD))
                                        .w(label_width
                                            + design::space::inside(design::space::CONTROL)
                                            + design::space::scaled(design::space::FIELD) * 2.
                                            + design::glyph::SMALL
                                            + design::border_width() * 2.)
                                        .max_w_full()
                                        .border_color(if open { p.accent } else { p.stroke })
                                        .when(!open, |d| d.child(widgets::control_edge(&p)))
                                },
                            )
                            .when(disabled, |d| d.opacity(design::opacity::DISABLED))
                            .when(!disabled, |d| {
                                d.active(move |s| s.text_color(p.muted)).on_mouse_down(
                                    MouseButton::Left,
                                    move |_, w, cx| {
                                        trigger.open(!open, w, cx);
                                        cx.stop_propagation();
                                    },
                                )
                            })
                            .child(div().min_w_0().truncate().child(text))
                            .child(widgets::DisclosureArrow(open))
                            .child(
                                canvas(
                                    move |b, _, cx| state.read(cx).bounds.set(b.dilate(px(1.))),
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            ),
                    ),
            )
            .children(popup)
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::{Cell, Popup, design};
    use gpui_kit::{AppContext, TestAppContext};

    #[test]
    fn a_reopened_popup_continues_from_the_closing_frame() {
        let app = TestAppContext::single();
        app.update(|cx| {
            cx.set_reduce_motion(false);
            let popup = cx.new(|cx| Popup {
                focus: cx.focus_handle(),
                bounds: Cell::default(),
                active: None,
                opened: None,
                leaving: None,
                scroll: Default::default(),
            });
            popup.update(cx, |popup, cx| {
                let now = cx.background_executor().now();
                popup.begin(now - design::timing::CONTROL / 2, false);
                popup.close(cx);
                let mid = now + design::timing::FAST / 2;
                let fraction = popup.fraction(mid);
                assert!(fraction > 0. && fraction < 1.);
                popup.begin(mid, false);
                assert_eq!(popup.fraction(mid), fraction);
                popup.begin(mid, true);
                assert_eq!(popup.fraction(mid), 1.);
                cx.set_reduce_motion(true);
                popup.close(cx);
                assert!(popup.leaving.is_none());
            });
        });
    }
}
