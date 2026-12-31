//! Composed inputs use Kit's IME, text selection, undo and calendar engines.
use super::*;
use crate::{design, i18n::labels};
use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::input as kit_input;

/// Fixed-length numeric input. The host owns the digits, length and masking in
/// [OtpState]. Programmatic updates are silent and do not validate the value.
#[derive(IntoElement)]
pub struct OtpInput {
    state: Entity<OtpState>,
    groups: usize,
    label: SharedString,
    change: Option<Callback<SharedString>>,
    complete: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}

impl OtpInput {
    pub fn new(state: &Entity<OtpState>) -> Self {
        Self {
            state: state.clone(),
            groups: 2,
            label: labels().verification_code.into(),
            change: None,
            complete: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    /// Split the cells into evenly sized groups. The default is two.
    pub fn groups(mut self, groups: usize) -> Self {
        self.groups = groups;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    /// Keyboard entry filled the last cell. The host decides whether to submit.
    pub fn on_complete(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.complete = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for OtpInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.clone();
        watch_event(
            &self.state,
            "otp-events",
            move |event: &OtpEvent, w, cx| {
                let handler = match event {
                    OtpEvent::Change => &self.change,
                    OtpEvent::Complete => &self.complete,
                    OtpEvent::Focus | OtpEvent::Blur => return,
                };
                if let Some(f) = handler {
                    let value = state.read(cx).value().clone();
                    f(&value, w, cx);
                }
            },
            w,
            cx,
        );
        div()
            .id(("otp", self.state.entity_id()))
            .role(Role::Group)
            .aria_label(self.label)
            // Kit's cells have their own mouse listeners even in a disabled field.
            .when(self.disabled, |d| {
                d.capture_any_mouse_down(|event, _, cx| {
                    if event.button == MouseButton::Left {
                        cx.stop_propagation();
                    }
                })
            })
            .child(
                kit_input::OtpInput::new(&self.state)
                    .groups(self.groups)
                    .with_size(self.size)
                    .disabled(self.disabled),
            )
            .a11y_disabled(self.disabled)
    }
}

#[derive(IntoElement)]
pub struct MaskedInput {
    state: Entity<InputState>,
    label: SharedString,
    change: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl MaskedInput {
    /// 9 accepts a digit, A a letter, # either, and * any character.
    pub fn state(mask: &str, w: &mut Window, cx: &mut Context<InputState>) -> InputState {
        InputState::new(w, cx).mask_pattern(mask)
    }
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            label: "".into(),
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for MaskedInput {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        TextField::new(&self.state)
            .label(self.label)
            .disabled(self.disabled)
            .with_size(self.size)
            .when_some(self.change, |field, f| {
                field.on_change(move |s, w, cx| f(s, w, cx))
            })
    }
}

#[derive(IntoElement)]
pub struct NumberInput {
    input: kit_input::NumberInput,
    appearance: bool,
    state: Entity<InputState>,
    unit: SharedString,
    label: SharedString,
    change: Option<Callback<Option<f64>>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl NumberInput {
    kit_options!(input;
        placeholder(text:impl Into<SharedString>),
        prefix(content:impl IntoElement),
        accessibility_id(id:impl Into<SharedString>),
        stepper(enabled:bool),
    );
    pub fn suffix(mut self, content: impl IntoElement) -> Self {
        self.unit = "".into();
        self.input = self.input.suffix(content);
        self
    }
    pub fn appearance(mut self, visible: bool) -> Self {
        self.appearance = visible;
        self
    }
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }

    pub fn state(
        range: std::ops::RangeInclusive<f64>,
        step: f64,
        decimals: usize,
        w: &mut Window,
        cx: &mut Context<InputState>,
    ) -> InputState {
        let (a, b) = range.into_inner();
        let step = if step.is_finite() && step > 0. {
            step
        } else {
            1.
        };
        let input = InputState::new(w, cx)
            .mask_pattern(base::input::MaskPattern::Number {
                separator: None,
                fraction: Some(decimals.min(12)),
            })
            .step(step);
        if a.is_finite() && b.is_finite() {
            input.min(a.min(b)).max(a.max(b))
        } else {
            input
        }
    }
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            unit: "".into(),
            input: kit_input::NumberInput::new(state),
            appearance: true,
            label: "".into(),
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn unit(mut self, unit: impl Into<SharedString>) -> Self {
        self.unit = unit.into();
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn on_change(mut self, f: impl Fn(&Option<f64>, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for NumberInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let callback = self.change;
        field::watch_field(
            &self.state,
            Some(Rc::new(move |s, w, cx| {
                if let Some(f) = &callback {
                    f(&s.parse::<f64>().ok().filter(|n| n.is_finite()), w, cx);
                }
            })),
            w,
            cx,
        );
        let focused = !self.disabled && self.state.read(cx).focus_handle(cx).is_focused(w);
        div()
            .w_full()
            .relative()
            .h(height(self.size))
            .child(
                field::frame_surface(p, focused, self.appearance, true)
                    .size_full()
                    .flex()
                    .items_center()
                    .child(
                        self.input
                            .appearance(false)
                            .with_size(self.size)
                            .accessibility_label(self.label)
                            .disabled(self.disabled)
                            .when(!self.unit.is_empty(), |input| {
                                input.suffix(div().text_color(p.muted).child(self.unit))
                            }),
                    )
                    .map(|face| {
                        field::interactive(
                            self.state.entity_id(),
                            self.appearance && !self.disabled && !focused,
                            face,
                        )
                    }),
            )
            .child(field::focus_line(
                self.state.entity_id(),
                p.accent,
                self.appearance && focused,
            ))
    }
}

#[derive(IntoElement)]
pub struct DateTimePicker {
    inner: DatePicker,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl DateTimePicker {
    pub fn state(
        precision: TimePrecision,
        w: &mut Window,
        cx: &mut Context<DatePickerState>,
    ) -> DatePickerState {
        DatePickerState::new(w, cx).time_precision(precision)
    }
    pub fn new(state: &Entity<DatePickerState>) -> Self {
        Self {
            inner: DatePicker::new(state),
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn placeholder(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.placeholder(label);
        self
    }
    pub fn clearable(mut self, yes: bool) -> Self {
        self.inner = self.inner.clearable(yes);
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&DatePickerEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_change(f);
        self
    }
}
impl RenderOnce for DateTimePicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.inner.with_size(self.size).disabled(self.disabled)
    }
}

#[derive(IntoElement)]
pub struct AutoComplete {
    input: Entity<InputState>,
    items: Vec<SharedString>,
    placeholder: SharedString,
    change: Option<Callback<SharedString>>,
    select: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl AutoComplete {
    pub fn new(input: &Entity<InputState>) -> Self {
        Self {
            input: input.clone(),
            items: vec![],
            placeholder: labels().search.into(),
            change: None,
            select: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn placeholder(mut self, value: impl Into<SharedString>) -> Self {
        self.placeholder = value.into();
        self
    }
    pub fn item(mut self, item: impl Into<SharedString>) -> Self {
        self.items.push(item.into());
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }
    /// Query changes can schedule asynchronous lookups in the host.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    pub fn on_confirm(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
}
#[derive(Default)]
struct Completion {
    active: Option<SharedString>,
    closed: bool,
    anchor: std::cell::Cell<Bounds<Pixels>>,
    scroll: ScrollHandle,
}
impl RenderOnce for AutoComplete {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::View(self.input.entity_id());
        let state = w.use_keyed_state((id.clone(), "completion"), cx, |_, _| Completion::default());
        let query = self.input.read(cx).value();
        let term = crate::search_fold::fold(query.trim());
        let mut seen = std::collections::HashSet::with_capacity(8);
        let items: Rc<Vec<_>> = Rc::new(
            self.items
                .into_iter()
                .filter(|s| crate::search_fold::contains(s, &term))
                .filter(|value| seen.insert(value.clone()))
                .take(8)
                .collect(),
        );
        let current = state
            .read(cx)
            .active
            .as_ref()
            .and_then(|active| items.iter().position(|value| value == active))
            .unwrap_or_default();
        let open = !self.disabled
            && !state.read(cx).closed
            && !items.is_empty()
            && self.input.read(cx).focus_handle(cx).is_focused(w);
        let field = self.input.clone();
        let choose = {
            let state = state.clone();
            move |value: &SharedString, w: &mut Window, cx: &mut App| {
                state.update(cx, |s, _| s.closed = true);
                field.update(cx, |input, cx| input.set_value(value.clone(), w, cx));
                if let Some(f) = &self.select {
                    f(value, w, cx);
                }
                w.refresh();
            }
        };
        let input = TextField::new(&self.input)
            .with_size(self.size)
            .placeholder(self.placeholder.clone())
            .disabled(self.disabled)
            .on_change({
                let state = state.clone();
                move |text, w, cx| {
                    state.update(cx, |s, _| {
                        s.active = None;
                        s.closed = false;
                        s.scroll.set_offset(Point::default());
                    });
                    if let Some(f) = &self.change {
                        f(text, w, cx);
                    }
                    w.refresh();
                }
            });
        let p = Palette::current(cx);
        let measure = state.clone();
        let row = height(self.size);
        let mut root = div().id(id).relative().w_full().child(input).child(
            canvas(
                move |bounds, w, cx| {
                    if measure.read(cx).anchor.replace(bounds) != bounds && open {
                        w.defer(cx, |w, _| w.refresh());
                    }
                },
                |_, _, _, _| {},
            )
            // A parent can stretch the wrapper to the whole window. Measure
            // the field itself so unused space stays available for suggestions.
            .absolute()
            .top_0()
            .left_0()
            .w_full()
            .h(row),
        );
        if !open {
            return root;
        }
        let layout = widgets::OptionLayout::new(row, cx);
        let anchor = state.read(cx).anchor.get();
        if anchor.size.width <= px(0.) || anchor.size.height <= px(0.) {
            return root;
        }
        let (bounds, _) = layout.popup_bounds(
            anchor,
            w.viewport_size(),
            size(anchor.size.width, layout.height(items.len())),
        );
        let pop = div()
            .absolute()
            .top(bounds.top())
            .left(bounds.left())
            .w(bounds.size.width)
            .h(bounds.size.height)
            .id("suggestions")
            .track_scroll(&state.read(cx).scroll)
            .overflow_y_scroll()
            .debug_selector(|| "suggestions-list".into())
            .role(Role::ListBox)
            .aria_label(self.placeholder)
            .occlude()
            .bg(widgets::flyout_background(p.flyout))
            .rounded(design::radius::surface())
            .border(layout.border)
            .border_color(p.stroke_strong)
            .px(layout.inset)
            .py(layout.vertical)
            .flex()
            .flex_col()
            .children(items.iter().enumerate().map(|(i, value)| {
                let select = choose.clone();
                let value = value.clone();
                let label = if !term.is_empty()
                    && let Some((a, b)) = match_range(&value, &term)
                {
                    div()
                        .flex()
                        .child(value[..a].to_string())
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(p.accent)
                                .child(value[a..b].to_string()),
                        )
                        .child(value[b..].to_string())
                } else {
                    div().child(value.clone())
                };
                div()
                    .id(value.clone())
                    .role(Role::ListBoxOption)
                    .aria_selected(i == current)
                    .aria_position_in_set(i)
                    .aria_size_of_set(items.len())
                    .aria_label(value.clone())
                    .debug_selector(move || format!("suggestion-{i}"))
                    .h(layout.pitch)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                        w.prevent_default();
                        select(&value, w, cx);
                        cx.stop_propagation();
                    })
                    .child(
                        layout
                            .face(p, i == current, false)
                            .debug_selector(move || format!("suggestion-face-{i}"))
                            .child(label.min_w_0().truncate()),
                    )
            }));
        root = root
            .when(
                w.is_a11y_active()
                    && w.last_input_was_keyboard()
                    && !self.input.read(cx).is_composing(),
                |d| {
                    d.child(
                        LiveRegion::new("suggestion-cursor", items[current].clone())
                            .absolute()
                            .size(px(1.))
                            .overflow_hidden()
                            .text_color(transparent_black()),
                    )
                },
            )
            .child(
                deferred(anchored().position(Point::default()).child(pop))
                    .with_priority(base::POPUP_PRIORITY + 1),
            )
            .capture_key_down(move |e, w, cx| {
                if super::field::composing(&self.input, &e.keystroke.key, cx) {
                    cx.stop_propagation();
                    return;
                }
                match e.keystroke.key.as_str() {
                    "up" | "down" => state.update(cx, |s, _| {
                        let index = if e.keystroke.key == "up" {
                            current.saturating_sub(1)
                        } else {
                            (current + 1).min(items.len() - 1)
                        };
                        s.active = Some(items[index].clone());
                        s.scroll.scroll_to_item(index);
                    }),
                    "enter" => choose(&items[current], w, cx),
                    "escape" => state.update(cx, |s, _| s.closed = true),
                    _ => return,
                }
                w.refresh();
                cx.stop_propagation();
            });
        root
    }
}
fn match_range(text: &str, term: &str) -> Option<(usize, usize)> {
    // Unicode case folding can change byte lengths. Only slice at original boundaries.
    let folded = crate::search_fold::fold(text);
    let a = folded.find(term)?;
    let b = a + term.len();
    if folded.len() == text.len() && text.is_char_boundary(a) && text.is_char_boundary(b) {
        Some((a, b))
    } else {
        None
    }
}
