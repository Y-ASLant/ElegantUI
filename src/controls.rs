//! Stateful input and arrangement controls.
use super::*;
use crate::component::{ControlSize, Disableable, Sizable};
use crate::design;
use crate::design::control_height as height;
use crate::i18n::labels;
use crate::{
    gesture::{self, Phase},
    recorder::{self, Effect, Hint, Mods, Recording},
    reorder::{Flow, Reorder},
};
use gpui_kit::base::Button;

/// Numeric stepper with press-and-hold, keyboard stepping and bounded values.
pub struct Stepper {
    value: i32,
    limits: std::ops::RangeInclusive<i32>,
    step: i32,
    unit: SharedString,
    repeat: Option<Task<()>>,
    hovered: Option<bool>,
    focus: FocusHandle,
    size: ControlSize,
    disabled: bool,
}
impl EventEmitter<i32> for Stepper {}
impl Stepper {
    pub fn new(value: i32, limits: std::ops::RangeInclusive<i32>, cx: &mut Context<Self>) -> Self {
        let lo = *limits.start();
        let hi = (*limits.end()).max(lo);
        Self {
            value: value.clamp(lo, hi),
            limits: lo..=hi,
            step: 1,
            unit: "".into(),
            repeat: None,
            hovered: None,
            focus: cx.focus_handle().tab_stop(true),
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn unit(mut self, text: impl Into<SharedString>) -> Self {
        self.unit = text.into();
        self
    }
    pub fn step(mut self, delta: i32) -> Self {
        self.step = delta.max(1);
        self
    }
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            self.repeat = None;
            self.hovered = None;
            cx.notify();
        }
    }
    pub fn value(&self) -> i32 {
        self.value
    }
    pub fn set_value(&mut self, value: i32, cx: &mut Context<Self>) {
        let value = value.clamp(*self.limits.start(), *self.limits.end());
        if value != self.value {
            self.value = value;
            cx.notify();
        }
    }
    fn adjust(&mut self, by: i32, cx: &mut Context<Self>) -> bool {
        if self.disabled {
            return false;
        }
        let old = self.value;
        self.set_value(self.value.saturating_add(by.saturating_mul(self.step)), cx);
        if old != self.value {
            cx.emit(self.value);
            true
        } else {
            false
        }
    }
    fn press(&mut self, by: i32, cx: &mut Context<Self>) {
        if !self.adjust(by, cx) {
            return;
        }
        let mut next = Instant::now() + scrollbar::REPEAT_DELAY;
        self.repeat = Some(cx.spawn(async move |owner, cx| {
            loop {
                cx.background_executor()
                    .timer(next.saturating_duration_since(Instant::now()))
                    .await;
                if !owner
                    .update(cx, |state, cx| state.adjust(by, cx))
                    .unwrap_or(false)
                {
                    break;
                }
                // Keep a 50 ms cadence despite Windows timer rounding. Do not
                // replay missed ticks in a burst after the UI thread was busy.
                next += scrollbar::REPEAT_INTERVAL;
                let now = Instant::now();
                if next <= now {
                    next = now + scrollbar::REPEAT_INTERVAL;
                }
            }
        }));
    }
}
impl Render for Stepper {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let group = SharedString::from(format!("stepper-{}", cx.entity_id()));
        let focused = !self.disabled && self.focus.is_focused(w);
        let arrow = |up: bool| {
            let by = if up { 1 } else { -1 };
            let enabled = !self.disabled
                && if up {
                    self.value < *self.limits.end()
                } else {
                    self.value > *self.limits.start()
                };
            let lit = enabled && self.hovered == Some(up);
            let tone = theme::token(
                if lit {
                    "spin-arrow-hover"
                } else {
                    "spin-arrow"
                },
                p.dark,
            );
            let image = assets::spin_arrow(up, tone, w.scale_factor(), cx);
            div()
                .id(if up { "increase" } else { "decrease" })
                .debug_selector(move || {
                    if up {
                        "step-up".into()
                    } else {
                        "step-down".into()
                    }
                })
                .relative()
                .flex_1()
                .w_full()
                .when(!enabled, |d| d.opacity(0.45))
                .when(enabled, |d| {
                    d.rounded(design::radius::inset())
                        .active(move |s| s.bg(p.press))
                })
                .when_some(image, |d, image| {
                    d.child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, w, _| {
                                let snap = |v: Pixels| w.pixel_snap(v);
                                let origin = bounds.center() - point(px(7.5), px(4.5));
                                let rect = Bounds::new(
                                    point(snap(origin.x), snap(origin.y)),
                                    size(px(15.), px(9.)),
                                );
                                let _ =
                                    w.paint_image(rect, rect, Default::default(), image, 0, false);
                            },
                        )
                        .absolute()
                        .inset_0(),
                    )
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |state, _, w, cx| {
                        if state.disabled {
                            return;
                        }
                        state.focus.focus(w, cx);
                        state.press(by, cx);
                        cx.stop_propagation();
                    }),
                )
                .on_mouse_up(
                    MouseButton::Left,
                    cx.listener(|state, _, _, _| state.repeat = None),
                )
                .on_mouse_up_out(
                    MouseButton::Left,
                    cx.listener(|state, _, _, _| state.repeat = None),
                )
                .on_hover(cx.listener(move |state, over: &bool, _, cx| {
                    if *over && !state.disabled {
                        state.hovered = Some(up);
                    } else if state.hovered == Some(up) {
                        state.hovered = None;
                        state.repeat = None;
                    }
                    cx.notify();
                }))
                .on_mouse_move(cx.listener(|state, ev: &MouseMoveEvent, _, _| {
                    if ev.pressed_button != Some(MouseButton::Left) {
                        state.repeat = None;
                    }
                }))
        };
        div()
            .id("stepper")
            .group(group.clone())
            .relative()
            .role(Role::SpinButton)
            .aria_label(format!("{} {}", self.value, self.unit))
            .track_focus(&self.focus)
            .tab_stop(!self.disabled)
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .flex()
            .items_center()
            .h(height(self.size))
            .px(design::space::FIELD)
            .rounded(design::radius::control())
            .border(design::border_width())
            .border_color(p.stroke)
            .bg(if focused {
                p.control_checked
            } else {
                p.control_face
            })
            .when(!focused && !self.disabled, |d| {
                d.hover(move |s| s.bg(p.control_hover))
            })
            .child(
                div()
                    .min_w(px(68.))
                    .child(format!("{} {}", self.value, self.unit)),
            )
            .child(
                div()
                    .id("spin-buttons")
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .w(px(15.))
                    .h((design::typography::body() * 1.4).min(height(self.size) - px(2.)))
                    .bg(theme::token("spin-face", p.dark))
                    .when(!focused, |d| {
                        d.opacity(0.)
                            .when(!self.disabled, |d| d.group_hover(group, |s| s.opacity(1.)))
                    })
                    .child(arrow(true))
                    .child(arrow(false)),
            )
            .child(if focused {
                widgets::accent_edge(p.accent, px(2.))
            } else {
                widgets::control_edge(&p)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|s, _, w, cx| {
                    if !s.disabled {
                        s.focus.focus(w, cx)
                    }
                }),
            )
            .on_key_down(cx.listener(|state, e: &KeyDownEvent, _, cx| {
                let delta = match e.keystroke.key.as_str() {
                    "up" => 1,
                    "down" => -1,
                    "pageup" => 10,
                    "pagedown" => -10,
                    _ => return,
                };
                state.adjust(delta, cx);
                cx.stop_propagation();
            }))
    }
}

fn modifiers(m: Modifiers) -> Mods {
    Mods {
        ctrl: m.control,
        shift: m.shift,
        alt: m.alt,
        win: m.platform,
    }
}
/// Records a chord while focused. This component never registers a system shortcut.
pub struct ShortcutRecorder {
    value: String,
    recording: Option<Recording>,
    focus: FocusHandle,
    size: ControlSize,
    disabled: bool,
    message: Option<&'static str>,
    flash: Option<Instant>,
}
impl EventEmitter<String> for ShortcutRecorder {}
impl ShortcutRecorder {
    pub fn new(value: impl Into<String>, cx: &mut Context<Self>) -> Self {
        Self {
            value: value.into(),
            focus: cx.focus_handle().tab_stop(true),
            size: ControlSize::Medium,
            disabled: false,
            recording: None,
            message: None,
            flash: None,
        }
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        if self.disabled != disabled {
            self.disabled = disabled;
            self.recording = None;
            self.message = None;
            cx.notify();
        }
    }
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let next = value.into();
        if next != self.value || self.active() {
            self.value = next;
            self.recording = None;
            self.message = None;
            cx.notify();
        }
    }
    pub fn active(&self) -> bool {
        self.recording.is_some()
    }
    fn accept(&mut self, effect: Effect, cx: &mut Context<Self>) {
        match effect {
            Effect::Cancel => {
                self.recording = None;
                self.message = None;
            }
            Effect::Commit(key) if matches!(recorder::judge(&key), recorder::Verdict::Block(_)) => {
                self.message = Some(labels().shortcut_conflict);
                self.recording = Some(Recording::default());
            }
            Effect::Commit(key) => {
                self.flash = (!cx.reduce_motion()).then(Instant::now);
                self.value = key;
                self.recording = None;
                self.message = None;
                cx.emit(self.value.clone());
            }
            Effect::Disable => {
                self.value.clear();
                self.recording = None;
                self.message = None;
                cx.emit(String::new());
            }
            Effect::None => {
                self.message = self
                    .recording
                    .as_ref()
                    .and_then(|r| r.hint.as_ref())
                    .map(|hint| match hint {
                        Hint::NoKey => labels().shortcut_missing,
                        Hint::Order => labels().shortcut_order,
                        Hint::LockKey => labels().shortcut_lock,
                        Hint::MultipleKeys => labels().shortcut_multiple,
                        Hint::Unsupported(_) => labels().shortcut_unsupported,
                    });
            }
        }
        cx.notify();
    }
}
impl Render for ShortcutRecorder {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        if self.disabled || self.active() || cx.reduce_motion() || self.value.is_empty() {
            self.flash = None;
        }
        let flash = self
            .flash
            .map_or(0., |at| (1. - at.elapsed().as_secs_f32() / 1.2).max(0.));
        if flash > 0. {
            crate::motion::request_frame(w, cx);
        }
        let keys = if let Some(r) = &self.recording {
            r.chord
                .iter()
                .map(|key| match key {
                    recorder::ChordKey::Key(name) => name.clone(),
                    recorder::ChordKey::Modifier(name) => name.to_string(),
                    recorder::ChordKey::Lock => "Caps Lock".into(),
                })
                .collect()
        } else {
            recorder::shortcut_keys(&self.value)
        };
        let idle = keys.is_empty();
        let keys = if idle {
            vec![if self.active() {
                labels().shortcut_prompt.to_owned()
            } else {
                labels().unset.to_owned()
            }]
        } else {
            keys
        };
        let label = crate::i18n::interpolate(labels().record_shortcut, keys.join("+"));
        let caps = component::Keycaps::new(keys)
            .inactive(idle || self.disabled)
            .flash(flash)
            .with_size(self.size);
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .child(
                Button::new("record")
                    .disabled(self.disabled)
                    .when(self.disabled, |b| b.opacity(design::opacity::DISABLED))
                    .track_focus(&self.focus)
                    .accessibility_label(label)
                    .gap_2()
                    .h(height(self.size))
                    .px_2()
                    .rounded(design::radius::control())
                    .when(self.active(), |b| {
                        b.bg(p.accent.opacity(design::opacity::SELECTED))
                    })
                    .when(!self.disabled && !self.active(), |b| {
                        b.hover(move |s| s.bg(p.hover))
                    })
                    .relative()
                    .when(!self.disabled, |b| {
                        let pressed = if self.active() {
                            p.accent.opacity(design::opacity::SELECTED_PRESS)
                        } else {
                            p.press
                        };
                        b.active(move |s| s.bg(pressed))
                    })
                    .map(|b| {
                        crate::icon_motion::action_icon(
                            b,
                            "KeyboardIcon",
                            if self.active() { p.accent } else { p.muted },
                            px(16.),
                            !self.disabled,
                        )
                    })
                    .child(caps)
                    .on_click(cx.listener(|state, _, w, cx| {
                        if state.disabled {
                            return;
                        }
                        state.focus.focus(w, cx);
                        state.recording = if state.active() {
                            None
                        } else {
                            Some(Recording::default())
                        };
                        state.message = None;
                        cx.notify();
                    }))
                    .on_mouse_down_out(cx.listener(|s, _, _, cx| {
                        if s.active() {
                            s.accept(Effect::Cancel, cx)
                        }
                    }))
                    .on_modifiers_changed(cx.listener(|s, ev: &ModifiersChangedEvent, _, cx| {
                        if let Some(record) = &mut s.recording {
                            let effect = record.modifiers(modifiers(ev.modifiers), false);
                            s.accept(effect, cx);
                        }
                    }))
                    .capture_key_down(cx.listener(|s, e: &KeyDownEvent, _, cx| {
                        if let Some(record) = &mut s.recording {
                            let effect = record.key_down(
                                &e.keystroke.key,
                                modifiers(e.keystroke.modifiers),
                                e.is_held,
                            );
                            s.accept(effect, cx);
                            if e.keystroke.key != "tab" {
                                cx.stop_propagation();
                            }
                        }
                    }))
                    .on_key_up(cx.listener(|s, e: &KeyUpEvent, _, cx| {
                        if let Some(record) = &mut s.recording {
                            let effect = record.key_up(&e.keystroke.key);
                            s.accept(effect, cx);
                            cx.stop_propagation();
                        }
                    })),
            )
            .when_some(self.message, |d, hint| {
                d.child(
                    div()
                        .text_size(design::typography::caption())
                        .text_color(p.danger)
                        .child(hint),
                )
            })
    }
}

/// Stable item keys and pointer geometry are kept separate from the committed order.
pub struct Sortable {
    items: Vec<String>,
    motion: Reorder,
    flow: Flow,
}
impl EventEmitter<Vec<String>> for Sortable {}
impl Sortable {
    pub fn new(items: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            items: items.into_iter().map(Into::into).collect(),
            motion: Reorder::default(),
            flow: Flow::Stack { gap: 4. },
        }
    }
    pub fn wrap(mut self) -> Self {
        self.flow = Flow::Lines {
            gap: 4.,
            line_gap: 4.,
        };
        self
    }
    pub fn items(&self) -> &[String] {
        &self.items
    }
    fn shift(&mut self, key: &str, by: isize, cx: &mut Context<Self>) {
        if let Some(at) = self.items.iter().position(|k| k == key) {
            let target = at.saturating_add_signed(by).min(self.items.len() - 1);
            if target == at || self.motion.dragging() {
                return;
            }
            if !cx.reduce_motion() {
                self.motion.animate_swap(
                    "sort",
                    "body",
                    key,
                    &self.items[target],
                    cx.background_executor().now(),
                );
            }
            self.items.swap(at, target);
            cx.emit(self.items.clone());
            cx.notify();
        }
    }
    fn drag(&mut self, key: &str, event: gesture::Drag, cx: &mut Context<Self>) {
        let now = cx.background_executor().now();
        let animate = !cx.reduce_motion();
        match event.phase() {
            Phase::Start => {
                self.motion.press(event.position());
                self.motion.take(
                    "sort",
                    "body",
                    key,
                    self.flow,
                    self.items.clone(),
                    event.position(),
                );
            }
            Phase::Move => {
                self.motion.follow(event.position(), animate, now);
            }
            Phase::Cancel => self.motion.cancel(animate, now),
            Phase::End => {
                // A platform can coalesce the last move with button-up.
                self.motion.follow(event.position(), animate, now);
                if let Some(lift) = self.motion.release(animate, now)
                    && lift.moved().is_some()
                {
                    self.items = lift.order;
                    cx.emit(self.items.clone());
                }
            }
        }
        cx.notify();
    }
}
impl Render for Sortable {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_inset(w, cx);
        let material = crate::theme::has_material(w, cx);
        let now = cx.background_executor().now();
        if !cx.reduce_motion() && self.motion.moving(now) {
            crate::motion::request_frame(w, cx);
        }
        let lift = self.motion.current();
        let order = lift.as_ref().map_or(&self.items, |l| &l.order);
        let lines = matches!(self.flow, Flow::Lines { .. });
        div()
            .relative()
            .w_full()
            .flex()
            .gap_1()
            .when_else(lines, |d| d.flex_wrap(), |d| d.flex_col())
            .child(
                canvas(self.motion.recorder("sort", "body", ""), |_, _, _, _| {})
                    .absolute()
                    .inset_0(),
            )
            .children(order.iter().enumerate().map(|(index, key)| {
                let owner = cx.weak_entity();
                let id = SharedString::from(key.clone());
                let drag_key = key.clone();
                let lifted = lift.as_ref().filter(|l| &l.key == key);
                let offset = lifted
                    .and_then(|l| self.motion.lift_offset(l))
                    .unwrap_or_else(|| {
                        if cx.reduce_motion() {
                            Point::default()
                        } else {
                            self.motion.offset("sort", "body", key, now)
                        }
                    });
                let grip = gesture::grip(id.clone(), w, cx, move |event, _, cx| {
                    let _ = owner.update(cx, |s, cx| s.drag(&drag_key, event, cx));
                })
                .debug_selector(|| format!("grip-{key}"))
                .w(px(24.))
                .cursor(if lifted.is_some() {
                    CursorStyle::ClosedHand
                } else {
                    CursorStyle::OpenHand
                })
                .flex()
                .items_center()
                .justify_center()
                .child(icon(
                    "GripIcon",
                    if lifted.is_some() { p.accent } else { p.muted },
                ))
                .child(crate::component::action::Feedback(
                    div().rounded(design::radius::inset()),
                ));
                let button_key = key.clone();
                div()
                    .relative()
                    .h(px(30.))
                    .flex_shrink_0()
                    .when(lines, |d| d.w(px(98.)))
                    .child(
                        canvas(self.motion.recorder("sort", "body", key), |_, _, _, _| {})
                            .absolute()
                            .inset_0(),
                    )
                    .child(
                        div()
                            .id(id)
                            .relative()
                            .top(offset.y)
                            .left(offset.x)
                            .size_full()
                            .rounded(design::radius::selection())
                            .flex()
                            .items_center()
                            .border_1()
                            .border_color(if lifted.is_some() { p.accent } else { p.stroke })
                            // An item that crosses another row needs an opaque face.
                            .bg(
                                if material && lifted.is_none() && offset == Point::default() {
                                    p.layer_strong
                                } else {
                                    p.raised
                                },
                            )
                            .child(grip)
                            .child(div().flex_1().truncate().child(key.clone()))
                            .children(
                                [
                                    (-1, "ChevronUp", labels().move_up),
                                    (1, "ChevronDown", labels().move_down),
                                ]
                                .map(|(by, glyph, label)| {
                                    let k = button_key.clone();
                                    let disabled = if by < 0 {
                                        index == 0
                                    } else {
                                        index + 1 == order.len()
                                    };
                                    Button::new(glyph)
                                        .debug_selector(|| format!("shift-{key}-{by}"))
                                        .disabled(disabled)
                                        .when(disabled, |b| b.opacity(design::opacity::DISABLED))
                                        .size(px(20.))
                                        .rounded(design::radius::inset())
                                        .accessibility_label(label)
                                        .relative()
                                        .map(crate::ButtonExt::with_feedback)
                                        .map(|b| {
                                            crate::icon_motion::action_icon(
                                                b,
                                                glyph,
                                                p.muted,
                                                px(12.),
                                                !disabled,
                                            )
                                        })
                                        .on_click(
                                            cx.listener(move |s, _, _, cx| s.shift(&k, by, cx)),
                                        )
                                }),
                            ),
                    )
            }))
    }
}

impl Sizable for ShortcutRecorder {
    fn with_size(mut self, size: impl Into<ControlSize>) -> Self {
        self.size = size.into();
        self
    }
}
impl Disableable for ShortcutRecorder {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl Focusable for ShortcutRecorder {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Sizable for Stepper {
    fn with_size(mut self, size: impl Into<ControlSize>) -> Self {
        self.size = size.into();
        self
    }
}
impl Disableable for Stepper {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl Focusable for Stepper {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
