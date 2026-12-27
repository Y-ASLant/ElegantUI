use super::*;
use crate::design;
use crate::widgets::{accent_edge_for, placeholder};
use gpui_kit::component::input::Input;
use std::cell::RefCell;

/// The caller owns InputState so selection, IME and undo survive rerenders.
#[derive(IntoElement)]
pub struct TextField {
    state: Entity<InputState>,
    placeholder: SharedString,
    label: Option<SharedString>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    readonly: bool,
    clear: bool,
    change: Option<Callback<SharedString>>,
}
impl TextField {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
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
        let change = cx.subscribe_in(input, w, |watch, state, event, w, cx| {
            if matches!(event, InputEvent::Change) {
                let callback = watch.callback.borrow().clone();
                if let Some(callback) = callback {
                    callback(&state.read(cx).value(), w, cx);
                }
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
impl RenderOnce for TextField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        watch_field(&self.state, self.change, w, cx);
        let input = widgets::input(&self.state)
            .disabled(self.disabled)
            .readonly(self.readonly)
            .cleanable(self.clear && !self.readonly && !self.disabled);
        let label = self.label.unwrap_or_else(|| self.placeholder.clone());
        face(
            &self.state,
            input,
            self.placeholder,
            label,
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
    enabled: bool,
    height: Pixels,
    window: &Window,
    cx: &App,
) -> Div {
    let p = Palette::current(cx);
    let id = state.entity_id();
    let state = state.read(cx);
    let focused = enabled && state.focus_handle(cx).is_focused(window);
    let empty = state.text().len() == 0;
    let pad = design::space::scaled(design::space::FIELD);
    let face = surface(p, focused)
        .size_full()
        .px(pad)
        .flex()
        .items_center()
        .when(empty && !placeholder_text.is_empty(), |d| {
            d.child(
                placeholder(placeholder_text.clone(), pad, pad, &p)
                    .when(base::LayoutDirection::global(cx).is_rtl(), |d| {
                        d.justify_end()
                    }),
            )
        })
        .child(
            input
                .appearance(false)
                .px_0()
                .py_0()
                .text_size(design::typography::body())
                .aria_label(label),
        );
    div()
        .relative()
        .h(height)
        .child(interactive(id, enabled && !focused, face))
        .child(focus_line(id, p.accent, focused))
}

/// Keep the resting stroke inside the same outline on every input. The
/// animated focus line is a sibling so it sits on the outer bottom edge.
pub(super) fn surface(p: Palette, focused: bool) -> Div {
    div()
        .relative()
        .border(design::border_width())
        .border_color(p.stroke)
        .rounded(design::radius::control())
        .bg(if focused {
            p.layer_strong
        } else {
            p.control_face
        })
        .when(!focused, |d| d.child(widgets::control_edge(&p)))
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
