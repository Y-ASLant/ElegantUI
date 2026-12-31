use super::*;
use crate::design;
use crate::theme;
use crate::widgets::{accent_edge_for, placeholder};
use gpui_kit::component::input::{Input, InputEditsEvent};
use std::cell::RefCell;

/// The caller owns InputState so selection, IME and undo survive rerenders.
#[derive(IntoElement)]
pub struct TextField {
    frame: FieldFrame,
    state: Entity<InputState>,
    input: Input,
    event: Option<Callback<InputEvent>>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    invalid: bool,
    placeholder: SharedString,
    label: Option<SharedString>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    readonly: bool,
    clear: bool,
    change: Option<Callback<SharedString>>,
}
token_options!(TextField);
editing_options!(TextField, Input);
#[derive(Default)]
struct FieldFrame {
    plain: bool,
    borderless: bool,
    no_focus_border: bool,
    height: Option<DefiniteLength>,
}
impl TextField {
    kit_options!(input; id(id: impl Into<ElementId>));
    pub fn list<D: ListDelegate>(
        self,
        list: &Entity<gpui_kit::component::list::ListState<D>>,
    ) -> Self {
        self.configure_input(|input| input.list(list))
    }
    pub fn cleanable(self, enabled: bool) -> Self {
        self.clearable(enabled)
    }
    pub fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.frame.height = Some(height.into());
        self
    }
    pub fn h_full(self) -> Self {
        self.h(relative(1.))
    }
    pub fn appearance(mut self, visible: bool) -> Self {
        self.frame.plain = !visible;
        self
    }
    pub fn bordered(mut self, enabled: bool) -> Self {
        self.frame.borderless = !enabled;
        self
    }
    pub fn focus_bordered(mut self, enabled: bool) -> Self {
        self.frame.no_focus_border = !enabled;
        self
    }

    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            input: widgets::input(state),
            frame: FieldFrame::default(),
            event: None,
            prefix: None,
            suffix: None,
            invalid: false,
            placeholder: "".into(),
            label: None,
            size: ControlSize::Medium,
            disabled: false,
            readonly: false,
            clear: false,
            change: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }
    pub fn clearable(mut self, value: bool) -> Self {
        self.clear = value;
        self
    }
    /// Keep the prefix outside the editable value and its placeholder.
    pub fn prefix(mut self, content: impl IntoElement) -> Self {
        self.prefix = Some(content.into_any_element());
        self
    }
    pub fn suffix(mut self, content: impl IntoElement) -> Self {
        self.suffix = Some(content.into_any_element());
        self
    }
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
    pub fn content_type(self, kind: InputContentType) -> Self {
        self.configure_input(|input| input.content_type(kind))
    }
    /// Show Kit's reveal button. Enable masking on the InputState separately.
    pub fn mask_toggle(self) -> Self {
        self.configure_input(|input| input.mask_toggle())
    }
    /// Mirrors InputEvent::Change. Silent InputState::set_value updates do not fire it.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}

struct Watch {
    empty: bool,
    filtering: bool,
    _subscriptions: [Subscription; 4],
    callback: RefCell<Option<Callback<SharedString>>>,
}
pub(super) fn watch_field<M: base::input::InputModeKind>(
    input: &Entity<base::input::InputBaseState<M>>,
    callback: Option<Callback<SharedString>>,
    w: &mut Window,
    cx: &mut App,
) {
    let handle = input.read(cx).focus_handle(cx);
    let key = (ElementId::View(input.entity_id()), "text-field-watch");
    let watch = w.use_keyed_state(key, cx, |w, cx: &mut Context<Watch>| {
        let change = cx.subscribe_in(input, w, |watch, _, event: &InputEditsEvent, w, cx| {
            let Some(callback) = watch.callback.borrow().clone() else {
                return;
            };
            // Enter can be followed by a normalized, zero-length insertion.
            // It must not clear a validation error. Read the event's snapshot:
            // a later edit may already have changed the live entity.
            if let Some((_, text)) = event.edits().iter().rev().find(|(edit, _)| {
                edit.start_byte != edit.old_end_byte || edit.start_byte != edit.new_end_byte
            }) {
                callback(&SharedString::new(text.to_string()), w, cx);
            }
        });
        let observe = cx.observe(input, |watch, state, cx| {
            // Keep focus and caret updates independent of document size.
            let text = state.read(cx).text();
            let empty = text.len() == 0;
            let filtering = text.chars().any(|c| !c.is_whitespace());
            if watch.empty != empty || watch.filtering != filtering {
                watch.filtering = filtering;
                watch.empty = empty;
                cx.notify();
            }
        });
        let focus = cx.on_focus(&handle, w, |_, _, cx| cx.notify());
        let blur = cx.on_blur(&handle, w, |_, _, cx| cx.notify());
        Watch {
            empty: input.read(cx).text().len() == 0,
            filtering: input.read(cx).text().chars().any(|c| !c.is_whitespace()),
            _subscriptions: [change, focus, blur, observe],
            callback: RefCell::default(),
        }
    });
    *watch.read(cx).callback.borrow_mut() = callback;
}
/// Candidate navigation belongs to the IME until it commits the marked range.
/// Outer controls with capture handlers must check before the child receives it.
pub(super) fn composing<M: base::input::InputModeKind>(
    input: &Entity<base::input::InputBaseState<M>>,
    key: &str,
    cx: &App,
) -> bool {
    matches!(
        key,
        "enter" | "escape" | "tab" | "home" | "end" | "up" | "down"
    ) && input.read(cx).is_composing()
}

/// GPUI dispatches bound actions before raw key listeners. Guard both paths,
/// including Enter bubbling out to an enclosing form or dialog.
pub(super) fn guard_ime<M: base::input::InputModeKind>(
    root: Div,
    input: &Entity<base::input::InputBaseState<M>>,
) -> Div {
    let enter = input.clone();
    let escape = input.clone();
    let raw = input.clone();
    root.capture_action(move |_: &base::input::Enter, _, cx| {
        if enter.read(cx).is_composing() {
            cx.stop_propagation();
        }
    })
    .capture_action(move |_: &base::input::Escape, w, cx| {
        if escape.read(cx).is_composing() {
            use gpui_kit::EntityInputHandler;
            escape.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(None, "", None, w, cx);
            });
            cx.stop_propagation();
        }
    })
    .capture_key_down(move |event, _, cx| {
        if composing(&raw, &event.keystroke.key, cx) {
            cx.stop_propagation();
        }
    })
}

impl RenderOnce for TextField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        watch_field(&self.state, self.change, w, cx);
        if let Some(event) = self.event {
            watch_event(
                &self.state,
                "input-events",
                move |e, w, cx| event(e, w, cx),
                w,
                cx,
            );
        }
        let input = self
            .input
            .disabled(self.disabled)
            .readonly(self.readonly)
            .cleanable(self.clear && !self.readonly && !self.disabled);
        let label = self.label.unwrap_or_else(|| self.placeholder.clone());
        face(
            &self.state,
            input,
            self.placeholder,
            label,
            self.prefix,
            self.suffix,
            self.invalid,
            self.frame,
            !self.disabled,
            height(self.size),
            w,
            cx,
        )
        .when(self.disabled, |f| f.opacity(design::opacity::DISABLED))
    }
}
pub(crate) fn frame(
    state: &Entity<InputState>,
    input: Input,
    placeholder: SharedString,
    enabled: bool,
    height: Pixels,
    w: &Window,
    cx: &App,
) -> Div {
    face(
        state,
        input,
        placeholder.clone(),
        placeholder,
        None,
        None,
        false,
        FieldFrame::default(),
        enabled,
        height,
        w,
        cx,
    )
}
#[allow(clippy::too_many_arguments)]
fn face(
    state: &Entity<InputState>,
    input: Input,
    placeholder_text: SharedString,
    label: SharedString,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    invalid: bool,
    frame: FieldFrame,
    enabled: bool,
    height: Pixels,
    window: &Window,
    cx: &App,
) -> Div {
    let p = Palette::current(cx);
    let id = state.entity_id();
    let root = guard_ime(div(), state);
    let state = state.read(cx);
    let focused = enabled && state.focus_handle(cx).is_focused(window);
    let empty = state.text().len() == 0;
    let pad = design::space::scaled(design::space::FIELD);
    let rtl = base::LayoutDirection::global(cx).is_rtl();
    let has_slots = prefix.is_some() || suffix.is_some();
    let face = frame_surface(p, focused, !frame.plain, !frame.borderless)
        .when(invalid, |d| d.border_color(p.danger))
        .size_full()
        .px(pad)
        .flex()
        .items_center();
    let editor = |d: Div, inset| {
        d.when(empty && !placeholder_text.is_empty(), |d| {
            d.child(placeholder(placeholder_text, inset, inset, &p).when(rtl, |d| d.justify_end()))
        })
        .child(
            input
                .appearance(false)
                .px_0()
                .py_0()
                .text_size(design::typography::body())
                .aria_label(label),
        )
    };
    let face = if has_slots {
        face.when(rtl, |d| d.flex_row_reverse())
            .gap(design::space::scaled(design::space::RELATED))
            .children(prefix)
            .child(editor(
                div()
                    .relative()
                    .min_w_0()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center(),
                px(0.),
            ))
            .children(suffix)
    } else {
        editor(face, pad)
    };
    root.relative()
        .h(frame.height.unwrap_or_else(|| height.into()))
        .when(has_slots, |d| d.w_full())
        .child(interactive(
            id,
            enabled && !focused && !frame.plain && !frame.borderless,
            face,
        ))
        .child(focus_line(
            id,
            if invalid { p.danger } else { p.accent },
            focused && !frame.no_focus_border && !frame.plain,
        ))
}

/// Keep the resting stroke inside the same outline on every input. The
/// animated focus line is a sibling so it sits on the outer bottom edge.
pub(super) fn surface(p: Palette, focused: bool) -> Div {
    frame_surface(p, focused, true, true)
}
pub(super) fn frame_surface(p: Palette, focused: bool, appearance: bool, bordered: bool) -> Div {
    if !appearance {
        return div().relative();
    }

    div()
        .relative()
        .when(bordered, |d| d.border(design::border_width()))
        .border_color(p.stroke)
        .rounded(design::radius::control())
        .bg(if focused {
            p.layer_strong
        } else {
            p.control_face
        })
        .when(bordered && !focused, |d| d.child(widgets::control_edge(&p)))
}

// Sample the same pointer timing as buttons without intercepting text
// selection, IME, or the native control's own pointer events.
#[derive(IntoElement)]
struct InteractiveFace {
    id: EntityId,
    enabled: bool,
    face: Div,
}

pub(super) fn interactive(id: EntityId, enabled: bool, face: Div) -> impl IntoElement {
    InteractiveFace { id, enabled, face }
}

impl RenderOnce for InteractiveFace {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = ElementId::from((ElementId::View(self.id), "field-face"));
        let response = action::Response::sample(&id, !self.enabled, w, cx);
        let face = self.face.id(id);
        if response.hover == 0. && response.press == 0. {
            return response.bind(face);
        }
        let p = Palette::current(cx);
        let color = theme::mix(p.control_face, p.control_hover, response.hover);
        let color = theme::mix(color, p.control_checked, response.press);
        let stroke = theme::mix(p.stroke, p.stroke_strong, response.hover);
        response.bind(face.bg(color).border_color(stroke))
    }
}

// Mount the same channel at rest and while editing so repeated focus changes
// reverse smoothly. Its absolute position never changes the input's height.
#[derive(IntoElement)]
pub(super) struct FocusLine {
    id: EntityId,
    accent: Hsla,
    focused: bool,
    search: bool,
    radius: Pixels,
}
pub(super) fn focus_line(id: EntityId, accent: Hsla, focused: bool) -> FocusLine {
    FocusLine {
        id,
        accent,
        focused,
        search: false,
        radius: design::radius::control(),
    }
}
impl FocusLine {
    pub(super) fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    pub(super) fn search(mut self) -> Self {
        self.search = true;
        self
    }
}
impl RenderOnce for FocusLine {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::motion::transition(
            (ElementId::View(self.id), "input-focus"),
            f32::from(self.focused),
            crate::design::timing::CONTROL,
            w,
            cx,
        );
        // Reserve no layout slot, even while the line is invisible.
        accent_edge_for(transparent_black(), px(2.), self.radius)
            .flex()
            .justify_center()
            .when(self.focused && self.search, |d| {
                d.debug_selector(|| "search-edge".into())
            })
            .when(t > 0., |d| {
                d.child(
                    div()
                        .debug_selector(|| "focus-line-fill".into())
                        .h_full()
                        .w(relative(t))
                        .rounded(px(1.))
                        .bg(self.accent),
                )
            })
    }
}
