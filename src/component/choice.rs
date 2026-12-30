//! Controlled, keyed choices. Only the cursor, focus and popup placement are retained.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
use gpui_kit::base::A11yDisabledExt as _;
use std::{cell::Cell, time::Instant};

struct Popup {
    focus: FocusHandle,
    bounds: Cell<Bounds<Pixels>>,
    active: Option<SharedString>,
    opened: Option<(Instant, f32)>,
    leaving: Option<(Instant, f32)>,
    scroll: UniformListScrollHandle,
    variable: gpui_kit::ListState,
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
    disabled: bool,
}
type EmptyBuilder = Rc<dyn Fn(&mut Window, &App) -> AnyElement>;

#[derive(Clone, Default)]
struct Search {
    placeholder: Option<SharedString>,
    highlight: bool,
    bounce: bool,
    variable: bool,
    empty: Option<EmptyBuilder>,
}

/// Supply a distinct key for each option. Reordering or translating the labels does
/// not change the value delivered by on_change.
#[derive(IntoElement)]
pub struct Select {
    search: Search,
    plain: bool,
    cleanable: bool,
    id: ElementId,
    label: SharedString,
    placeholder: SharedString,
    items: Vec<Choice>,
    selected: Option<SharedString>,
    menu_width: Option<Pixels>,
    menu_max_h: Option<Pixels>,
    accessibility_id: Option<SharedString>,
    title_prefix: Option<SharedString>,
    clear: Option<Callback<ClickEvent>>,
    icon: Option<SharedString>,
    open_change: Option<Callback<bool>>,
    compact: bool,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    on_change: Option<Callback<SharedString>>,
}
impl Select {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
    pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self {
        self.label(text)
    }
    pub fn appearance(mut self, visible: bool) -> Self {
        self.plain = !visible;
        self
    }
    /// Gate the clear button without changing the controlled value or its callback.
    /// Provide on_clear to remove the key from the host.
    pub fn cleanable(mut self, enabled: bool) -> Self {
        self.cleanable = enabled;
        self
    }
    /// Enable filtering on labels and stable keys. Each opening starts with an empty query.
    pub fn search_placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.search.placeholder = Some(text.into());
        self
    }
    pub fn highlight_matches(mut self, enabled: bool) -> Self {
        self.search.highlight = enabled;
        self
    }
    /// Wrap long labels and measure options individually. Fixed rows remain the default.
    pub fn variable_item_height(mut self, variable: bool) -> Self {
        self.search.variable = variable;
        self
    }
    pub fn scroll_bounce(mut self, enabled: bool) -> Self {
        self.search.bounce = enabled;
        self
    }
    pub fn empty<E: IntoElement + 'static>(
        mut self,
        build: impl Fn(&mut Window, &App) -> E + 'static,
    ) -> Self {
        self.search.empty = Some(Rc::new(move |w, cx| build(w, cx).into_any_element()));
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            search: Search::default(),
            plain: false,
            cleanable: true,
            id: id.into(),
            label: "".into(),
            placeholder: labels().select.into(),
            items: vec![],
            selected: None,
            menu_width: None,
            menu_max_h: None,
            accessibility_id: None,
            title_prefix: None,
            clear: None,
            icon: None,
            open_change: None,
            compact: false,
            size: ControlSize::Medium,
            disabled: false,
            on_change: None,
        }
    }
    pub fn item(self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.item_disabled(key, label, false)
    }
    /// Unavailable rows remain visible, but keyboard and pointer activation skip them.
    pub fn item_disabled(
        mut self,
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        disabled: bool,
    ) -> Self {
        self.items.push(Choice {
            key: key.into(),
            label: label.into(),
            disabled,
        });
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        for item in items {
            let label = item.into();
            self.items.push(Choice {
                key: label.clone(),
                label,
                disabled: false,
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
    pub fn menu_width(mut self, width: Pixels) -> Self {
        self.menu_width = Some(width.max(px(1.)));
        self
    }
    pub fn menu_max_h(mut self, max_height: Pixels) -> Self {
        self.menu_max_h = Some(max_height.max(px(1.)));
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
    pub fn title_prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.title_prefix = Some(prefix.into());
        self
    }
    /// Request clearing the selected key. No sentinel key is emitted through on_change.
    pub fn on_clear(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.clear = Some(Rc::new(callback));
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }
    /// User-driven open and dismiss transitions, independent of value changes.
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.open_change = Some(Rc::new(f));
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
    search: Search,
    input: Option<Entity<InputState>>,
    query: SharedString,
    state: Entity<Popup>,
    items: Rc<[Choice]>,
    selected: Option<SharedString>,
    change: Option<Callback<SharedString>>,
    open_change: Option<Callback<bool>>,
    menu_width: Option<Pixels>,
    menu_max_h: Option<Pixels>,
}
impl List {
    fn active(&self, cx: &App) -> usize {
        let popup = self.state.read(cx);
        popup
            .active
            .as_ref()
            .or(self.selected.as_ref())
            .and_then(|key| self.items.iter().position(|i| !i.disabled && &i.key == key))
            .or_else(|| self.items.iter().position(|item| !item.disabled))
            .unwrap_or(0)
    }
    fn open(&self, visible: bool, w: &mut Window, cx: &mut App) {
        if visible == self.state.read(cx).opened.is_some()
            || (visible
                && self.search.empty.is_none()
                && self.items.iter().all(|item| item.disabled))
        {
            return;
        }
        let index = self.active(cx);
        self.state.update(cx, |popup, cx| {
            if visible {
                popup.active = self.items.get(index).map(|item| item.key.clone());
                popup.begin(cx.background_executor().now(), cx.reduce_motion());
                popup.focus.focus(w, cx);
                if self.search.variable {
                    // Seed estimates on the first layout, once we know the row pitch.
                    popup.variable.reset(0);
                } else {
                    popup.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
                }
                cx.notify();
            } else {
                popup.close(cx);
            }
        });
        if let Some(input) = &self.input {
            if visible {
                input.update(cx, |s, cx| {
                    s.set_value("", w, cx);
                    s.focus(w, cx);
                });
            } else if input.focus_handle(cx).is_focused(w) {
                self.state.read(cx).focus.clone().focus(w, cx);
            }
        }
        if let Some(f) = &self.open_change {
            f(&visible, w, cx);
        }
    }
    fn choose(&self, index: usize, w: &mut Window, cx: &mut App) {
        let Some(item) = self.items.get(index).filter(|item| !item.disabled) else {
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
    fn key(&self, event: &KeyDownEvent, w: &mut Window, cx: &mut App) {
        if self.state.read(cx).opened.is_none() {
            return;
        }
        // A platform can forward the candidate key before committing preedit.
        // Never turn that same key into a list action or a parent form submit.
        let key = event.keystroke.key.as_str();
        if matches!(key, "enter" | "escape" | "home" | "end" | "up" | "down")
            && self
                .input
                .as_ref()
                .is_some_and(|input| input.read(cx).is_composing())
        {
            cx.stop_propagation();
            return;
        }
        let i = self.active(cx);
        let enabled = |index: &usize| !self.items[*index].disabled;
        let n = self.items.len();
        if key == "enter" {
            self.choose(i, w, cx);
            cx.stop_propagation();
            return;
        }
        if n == 0 && !matches!(key, "escape" | "tab") {
            return;
        }
        let next = match key {
            "home" => (0..n).find(enabled),
            "end" => (0..n).rev().find(enabled),
            "up" => (0..i).rev().find(enabled),
            "down" => (i + 1..n).find(enabled),
            "escape" => {
                self.open(false, w, cx);
                cx.stop_propagation();
                return;
            }
            "tab" => {
                self.open(false, w, cx);
                return;
            }
            _ if self.input.is_none()
                && !event.keystroke.modifiers.modified()
                && key.chars().count() == 1 =>
            {
                let prefix = crate::search_fold::fold(key);
                (1..=n)
                    .map(|step| (i + step) % n)
                    .filter(enabled)
                    .find(|&index| {
                        let item = &self.items[index];
                        crate::search_fold::fold(&item.label).starts_with(&prefix)
                            || crate::search_fold::fold(&item.key).starts_with(&prefix)
                    })
            }
            _ => return,
        }
        .unwrap_or(i);
        self.state.update(cx, |s, cx| {
            s.active = Some(self.items[next].key.clone());
            if self.search.variable {
                s.variable.scroll_to_reveal_item(next);
            } else {
                s.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
            }
            cx.notify();
        });
        cx.stop_propagation();
    }
    fn flyout(
        &self,
        w: &mut Window,
        cx: &App,
        p: Palette,
        row: Pixels,
        label_width: Pixels,
        name: &SharedString,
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
        let header = if self.input.is_some() { row } else { px(0.) };
        let variable = self.search.variable;
        let limit = self
            .menu_max_h
            .unwrap_or_else(|| layout.height(9))
            .max(layout.height(1) + header);
        let available = room_above.max(room_below).max(px(12.));
        let minimum = layout.height(self.items.len().max(1)) + header;
        let scrollable = minimum > limit.min(available);
        let gutter = if scrollable || variable {
            px(crate::scrollbar::SIZE)
        } else {
            px(0.)
        };
        let padding = frame + layout.padding * 2. + gutter;
        let width = self
            .menu_width
            .unwrap_or_else(|| bounds.size.width.max(label_width + padding))
            .max(padding)
            .min((vp.width - px(16.)).max(px(1.)));
        // A single filtered option may still wrap. Measure only if the fixed
        // lower bound fits, stopping as soon as the menu reaches its cap.
        let mut wanted = minimum;
        if variable && !scrollable {
            let font = design::typography::body();
            let line = font * (f32::from(theme::ThemeStyle::current().tokens.line_height) / 100.);
            let inner = (width - padding).max(px(1.));
            for item in self.items.iter() {
                let run = theme::text_run(&item.label, FontWeight::NORMAL, cx);
                if let Ok(lines) =
                    w.text_system()
                        .shape_text(item.label.clone(), font, &[run], Some(inner), None)
                {
                    let content: Pixels = lines.iter().map(|l| l.size(line).height).sum();
                    let text_height =
                        content.ceil() + design::space::scaled(design::space::TIGHT) * 2.;
                    wanted += (text_height - row).max(px(0.));
                }
                if wanted >= limit.min(available) {
                    break;
                }
            }
        }
        let capped = wanted.min(limit);
        let above = room_below < capped && room_above > room_below;
        let h = capped
            .min(if above { room_above } else { room_below })
            .max(px(12.));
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
        let render_row = move |i: usize| {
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
                // AccessKit stores a zero-based index. The platform adapter
                // converts it to a human-readable position.
                .aria_position_in_set(i)
                .aria_size_of_set(list.items.len())
                .aria_selected(selected)
                .when(interactive && i == active && !choice.disabled, |row| {
                    row.aria_active_descendant()
                })
                .when_else(
                    variable,
                    |d| d.py((layout.pitch - row) / 2.),
                    |d| d.h(layout.pitch),
                )
                .flex()
                .items_center()
                .child(
                    layout
                        .face(p, selected, i == active)
                        .when(variable, |d| {
                            d.h_auto()
                                .min_h(row)
                                .py(design::space::scaled(design::space::TIGHT))
                        })
                        .debug_selector(move || format!("choice-face-{i}"))
                        .child(
                            div()
                                .min_w_0()
                                .when_else(
                                    variable,
                                    |d| d.w_full().line_height(theme::line_height()),
                                    |d| d.truncate(),
                                )
                                .child(if list.search.highlight && !list.query.is_empty() {
                                    label::Label::new(choice.label.clone())
                                        .highlights(list.query.clone())
                                        .into_any_element()
                                } else {
                                    choice.label.clone().into_any_element()
                                }),
                        ),
                )
                .when(choice.disabled, |d| d.opacity(design::opacity::DISABLED))
                .when(interactive && !choice.disabled, |d| {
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
                .a11y_disabled(choice.disabled)
        };
        let bounce = self.search.bounce && !cx.reduce_motion();
        let rows = if variable {
            if state.variable.item_count() != self.items.len() {
                state
                    .variable
                    .reset_with_uniform_height(self.items.len(), layout.pitch);
                state.variable.scroll_to(ListOffset {
                    item_ix: active,
                    offset_in_item: px(0.),
                });
            }
            let rows = gpui_kit::list(state.variable.clone(), move |ix, _, _| {
                render_row(ix).into_any_element()
            })
            .size_full();
            if bounce {
                base::ScrollBounce::new("choice-bounce", &state.variable, rows)
                    .enabled(true)
                    .into_any_element()
            } else {
                rows.into_any_element()
            }
        } else {
            let rows = uniform_list("options", self.items.len(), move |range, _, _| {
                range.map(&render_row).collect()
            })
            .track_scroll(&state.scroll)
            .size_full();
            if bounce {
                base::ScrollBounce::new("choice-bounce", &state.scroll, rows)
                    .enabled(true)
                    .into_any_element()
            } else {
                rows.into_any_element()
            }
        };
        let rows = if self.items.is_empty() {
            match &self.search.empty {
                Some(build) => build(w, cx),
                None => div()
                    .text_center()
                    .text_color(p.muted)
                    .child(labels().no_items)
                    .into_any_element(),
            }
        } else {
            rows
        };
        let rows = if let Some(input) = &self.input {
            let popup = self.state.clone();
            let search = input.clone();
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(
                    div()
                        .h(header)
                        .w_full()
                        .flex_shrink_0()
                        .debug_selector(|| "choice-search".into())
                        // GPUI dispatches actions before raw key events. If
                        // Escape reaches us during composition, cancel only
                        // the marked range and keep the committed query.
                        .capture_action(move |_: &base::input::Escape, w, cx| {
                            if search.read(cx).is_composing() {
                                use gpui_kit::EntityInputHandler;
                                search.update(cx, |input, cx| {
                                    input.replace_and_mark_text_in_range(None, "", None, w, cx);
                                });
                                cx.stop_propagation();
                            }
                        })
                        .child(
                            SearchField::new(input)
                                .placeholder(self.search.placeholder.clone().unwrap_or_default())
                                .with_size(header)
                                .on_change(move |_, _, cx| {
                                    popup.update(cx, |s, cx| {
                                        s.active = None;
                                        if variable {
                                            s.variable.scroll_to(ListOffset::default());
                                        } else {
                                            s.scroll.scroll_to_item(0, ScrollStrategy::Top);
                                        }
                                        cx.notify();
                                    })
                                }),
                        ),
                )
                .child(
                    div()
                        .id("filtered-options")
                        .relative()
                        .min_h_0()
                        .flex_1()
                        .w_full()
                        .when(interactive, |d| {
                            d.role(Role::ListBox).aria_label(name.clone())
                        })
                        .child(rows),
                )
                // The search field must retain text and IME focus. Announce
                // movement separately without treating it as a selection.
                .when(interactive && w.last_input_was_keyboard(), |d| {
                    let current = self
                        .items
                        .get(active)
                        .filter(|item| !item.disabled)
                        .map(|item| item.label.clone())
                        .unwrap_or_default();
                    d.child(
                        LiveRegion::new("active-option", current)
                            .absolute()
                            .size(px(1.))
                            .overflow_hidden()
                            .text_color(transparent_black()),
                    )
                })
                .into_any_element()
        } else {
            rows
        };
        // The deferred layer is a separate accessibility subtree. Transfer
        // keyboard focus to the list itself, never the window-sized backdrop.
        let body = div()
            .id("choice-options")
            .when(interactive && self.input.is_none(), |d| {
                d.role(Role::ListBox)
                    .aria_label(name.clone())
                    .track_focus(&state.focus)
            })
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
                    .bg(widgets::flyout_background(p.flyout))
                    .border(layout.border)
                    .border_color(p.stroke_strong)
                    .py(layout.vertical)
                    .pl(layout.inset)
                    .pr(layout.inset + gutter)
                    .text_size(design::typography::body())
                    .text_color(p.ink)
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .child(rows)
                    .when(variable, |d| {
                        d.child(scroll::Scrollbar::vertical(&state.variable).viewport_from_layout())
                    })
                    .when(!variable && wanted > h, |d| {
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
            variable: gpui_kit::ListState::new(0, ListAlignment::Top, px(100.)),
        });
        let disabled = self.disabled
            || if self.items.is_empty() {
                self.search.empty.is_none()
            } else {
                self.items.iter().all(|item| item.disabled)
            };
        let selected = self
            .items
            .iter()
            .find(|i| Some(&i.key) == self.selected.as_ref());
        let text = selected
            .map(|i| match &self.title_prefix {
                Some(prefix) => format!("{prefix}{}", i.label).into(),
                None => i.label.clone(),
            })
            .unwrap_or(self.placeholder.clone());
        let clear = self.clear.filter(|_| self.cleanable && selected.is_some());
        let color = if selected.is_none() { p.muted } else { p.ink };
        // Reserve the widest option without building one hidden element per row.
        // A large virtual list has a stable viewport instead of shaping every label.
        let label_width = if self.items.len() > 128 {
            px(160.)
        } else {
            self.items
                .iter()
                .map(|i| &i.label)
                .chain(std::iter::once(
                    selected.map_or(&self.placeholder, |item| &item.label),
                ))
                .map(|s| theme::text_width(s, design::typography::body(), w, cx).ceil())
                .max()
                .unwrap_or_default()
        };
        let prefix_width = self.title_prefix.as_ref().map_or(px(0.), |text| {
            theme::text_width(text, design::typography::body(), w, cx).ceil()
        });
        let open = !disabled && state.read(cx).opened.is_some();
        let input = self
            .search
            .placeholder
            .as_ref()
            .map(|_| w.use_keyed_state((self.id.clone(), "choice-query"), cx, InputState::new));
        let query = input
            .as_ref()
            .filter(|_| open)
            .map(|input| input.read(cx).value())
            .unwrap_or_default();
        let mut items = self.items;
        if !query.trim().is_empty() {
            let folded = crate::search_fold::fold(query.trim());
            items.retain(|item| {
                crate::search_fold::fold(&item.label).contains(&folded)
                    || crate::search_fold::fold(&item.key).contains(&folded)
            });
        }
        let list = List {
            input: input.clone(),
            search: self.search,
            query,
            state: state.clone(),
            items: items.into(),
            selected: self.selected,
            change: self.on_change,
            open_change: self.open_change,
            menu_width: self.menu_width,
            menu_max_h: self.menu_max_h,
        };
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
        let name = if self.label.is_empty() {
            text.clone()
        } else {
            self.label
        };
        let popup = if disabled {
            None
        } else {
            list.flyout(w, cx, p, height(self.size), label_width, &name)
        };
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let trigger = list.clone();
        let keyboard = list.clone();
        let confirm = list.clone();
        let clear_list = list.clone();
        let focus = state.read(cx).focus.clone();
        let keyboard_focus = !disabled && focus.is_focused(w) && w.last_input_was_keyboard();
        let focus_trigger = !open || input.is_some();
        div()
            .id((self.id.clone(), "select-shell"))
            .capture_key_down(move |ev, w, cx| keyboard.key(ev, w, cx))
            .child(
                base::Select::new(self.id)
                    .when_some(input, |d, input| {
                        d.content_focus_handle(&input.focus_handle(cx))
                    })
                    .when(focus_trigger, |d| d.focus_handle(&focus))
                    .open(open)
                    .disabled(disabled)
                    .accessibility_label(name)
                    .when_some(self.accessibility_id, |s, id| s.accessibility_id(id))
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
                                            + prefix_width
                                            + design::space::inside(design::space::CONTROL)
                                            + design::space::scaled(design::space::FIELD) * 2.
                                            + design::glyph::SMALL
                                            + design::border_width() * 2.)
                                        .max_w_full()
                                        .border_color(if open { p.accent } else { p.stroke })
                                        .when(!open && !self.plain, |d| {
                                            d.child(widgets::control_edge(&p))
                                        })
                                },
                            )
                            .when(self.plain, |d| d.bg(transparent_black()).border_0())
                            .when(keyboard_focus, |d| d.shadow(widgets::keyboard_outline(p)))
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
                            .map(|d| match (clear, self.icon) {
                                (Some(f), _) => d.child(
                                    Button::new("clear-choice")
                                        .xsmall()
                                        .icon("DismissIcon")
                                        .variant(Tone::Ghost)
                                        .accessibility_label(labels().clear_selection)
                                        .disabled(disabled)
                                        .on_click(move |ev, w, cx| {
                                            cx.stop_propagation();
                                            clear_list.open(false, w, cx);
                                            f(ev, w, cx);
                                        }),
                                ),
                                (_, Some(icon)) => {
                                    d.child(crate::icon(&icon, color).size(design::glyph::SMALL))
                                }
                                _ => d.child(widgets::DisclosureArrow(open)),
                            })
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
    use gpui_kit::{AppContext, ListAlignment, TestAppContext, px};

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
                variable: gpui_kit::ListState::new(0, ListAlignment::Top, px(100.)),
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
