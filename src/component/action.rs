//! Shared control faces for standalone views and Surface compatibility methods.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
use crate::widgets::control_edge_for;
use std::time::Instant;

#[derive(Default)]
struct Pointer {
    over: bool,
    pressed: bool,
    released: Option<Instant>,
}

// Capturing the release time also gives a short click feedback when the press
// and release both land before the next frame. Never move the hit rectangle.
pub(super) struct Response {
    pointer: Option<Entity<Pointer>>,
    pub(super) hover: f32,
    pub(super) press: f32,
}
impl Response {
    pub(super) fn sample(id: &ElementId, disabled: bool, w: &mut Window, cx: &mut App) -> Self {
        if disabled {
            return Self {
                pointer: None,
                hover: 0.,
                press: 0.,
            };
        }
        let pointer = w.use_keyed_state((id.clone(), "button-pointer"), cx, |_, _| {
            Pointer::default()
        });
        let state = pointer.read(cx);
        let over = state.over;
        let press = if state.pressed {
            1.
        } else if let Some(end) = state.released.filter(|_| !cx.reduce_motion()) {
            let t = cx
                .background_executor()
                .now()
                .saturating_duration_since(end)
                .as_secs_f32()
                / crate::motion::duration(crate::design::timing::CONTROL).as_secs_f32();
            if t < 1. {
                crate::motion::request_frame(w, cx);
                1. - theme::ease_enter(t)
            } else {
                0.
            }
        } else {
            0.
        };
        let hover = crate::motion::transition(
            (id.clone(), "button-over"),
            f32::from(over),
            crate::design::timing::CONTROL,
            w,
            cx,
        );
        Self {
            pointer: Some(pointer),
            hover,
            press,
        }
    }
    pub(super) fn bind<B: StatefulInteractiveElement>(self, button: B) -> B {
        self.bind_hover(button, None)
    }
    fn bind_hover<B: StatefulInteractiveElement>(
        self,
        button: B,
        hover: Option<Callback<bool>>,
    ) -> B {
        let Some(pointer) = self.pointer else {
            return button;
        };
        let down = pointer.clone();
        let up = pointer.clone();
        let cancel = pointer.clone();
        button
            .on_hover(move |over, w, cx| {
                pointer.update(cx, |state, cx| {
                    state.over = *over;
                    if !over {
                        state.pressed = false;
                    }
                    cx.notify();
                });
                if let Some(f) = &hover {
                    f(over, w, cx);
                }
            })
            .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                if cancel.read(cx).pressed {
                    cancel.update(cx, |state, cx| {
                        state.pressed = false;
                        state.over = false;
                        cx.notify();
                    });
                }
            })
            .capture_any_mouse_down(move |ev, _, cx| {
                if ev.button == MouseButton::Left {
                    down.update(cx, |state, cx| {
                        state.pressed = true;
                        state.released = None;
                        cx.notify();
                    });
                }
            })
            .capture_any_mouse_up(move |ev, _, cx| {
                if ev.button == MouseButton::Left && up.read(cx).pressed {
                    up.update(cx, |state, cx| {
                        state.pressed = false;
                        state.released =
                            (!cx.reduce_motion()).then(|| cx.background_executor().now());
                        cx.notify();
                    });
                }
            })
    }
}

/// Pointer feedback for custom faces (tiles, keycaps, chart legends). An
/// absolute child paints inside the host, without changing layout or focus.
#[derive(IntoElement)]
pub(crate) struct Feedback(pub(crate) Div);

impl RenderOnce for Feedback {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let id = ElementId::from("action-feedback");
        let response = Response::sample(&id, false, w, cx);
        let opacity = crate::design::opacity::HOVER * response.hover
            + crate::design::opacity::PRESS * response.press;
        response.bind(
            self.0
                .id(id)
                .absolute()
                .inset_0()
                .bg(p.ink.opacity(opacity)),
        )
    }
}

/// Opt-in state visualization for design tools. Natural is the normal runtime behavior.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviewState {
    #[default]
    Natural,
    Hover,
    Pressed,
    Focus,
    Disabled,
}

#[derive(IntoElement)]
pub struct Button {
    tooltip_placement: Option<Placement>,
    tooltip_action: Option<(Rc<dyn Action>, Option<SharedString>)>,
    preview: PreviewState,
    radius: Option<Pixels>,
    accent: Option<Hsla>,
    id: ElementId,
    text: SharedString,
    glyph: Option<SharedString>,
    glyph_size: Option<Pixels>,
    interaction: Interaction,
    on_hover: Option<Callback<bool>>,
    toggled: Option<bool>,
    pressed_style: Option<Box<StyleRefinement>>,
    highlighted: bool,
    outline: bool,
    compact: bool,
    caret: bool,
    role: Option<Role>,
    loading_icon: Option<SharedString>,
    expanded: Option<bool>,
    selected: Option<bool>,
    tone: Tone,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    loading: bool,
    on_click: Option<Callback<ClickEvent>>,
}
interaction_api!(Button, base::Button);
impl Selectable for Button {
    fn selected(mut self, selected: bool) -> Self {
        self.highlighted = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.highlighted
    }
}
impl Button {
    pub fn tooltip_placement(mut self, placement: Placement) -> Self {
        self.tooltip_placement = Some(placement);
        self
    }
    pub fn tooltip_with_action(
        mut self,
        tip: impl Into<SharedString>,
        action: &dyn Action,
        context: Option<&str>,
    ) -> Self {
        self.interaction.tooltip = Some(tip.into());
        self.tooltip_action = Some((
            Rc::from(action.boxed_clone()),
            context.map(SharedString::new),
        ));
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            tooltip_placement: None,
            tooltip_action: None,
            id: id.into(),
            text: "".into(),
            preview: PreviewState::Natural,
            radius: None,
            accent: None,
            glyph: None,
            glyph_size: None,
            interaction: Interaction::default(),
            on_hover: None,
            toggled: None,
            pressed_style: None,
            highlighted: false,
            outline: false,
            compact: false,
            caret: false,
            role: None,
            loading_icon: None,
            expanded: None,
            selected: None,
            tone: Tone::Plain,
            size: ControlSize::Medium,
            disabled: false,
            loading: false,
            on_click: None,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.glyph = Some(glyph.into());
        self
    }
    pub fn icon_size(mut self, size: Pixels) -> Self {
        self.glyph_size = Some(size);
        self
    }
    pub fn on_hover(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(f));
        self
    }
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
    pub fn active(mut self, style: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self {
        self.pressed_style = Some(Box::new(style(StyleRefinement::default())));
        self
    }
    pub fn rounded(self, radius: impl Into<button::ButtonRounded>) -> Self {
        use button::ButtonRounded;
        self.corner_radius(match radius.into() {
            ButtonRounded::None => px(0.),
            ButtonRounded::Small => design::radius::inset(),
            ButtonRounded::Medium => design::radius::control(),
            ButtonRounded::Large => design::radius::group(),
            ButtonRounded::Size(value) => value,
        })
    }
    /// Announce the pressed state. Use Selectable::selected to style it separately.
    pub fn toggled(mut self, value: bool) -> Self {
        self.toggled = Some(value);
        self
    }
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self
    }
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
    pub fn dropdown_caret(mut self, show: bool) -> Self {
        self.caret = show;
        self
    }
    pub fn loading_icon(mut self, name: impl Into<SharedString>) -> Self {
        self.loading_icon = Some(name.into());
        self
    }
    pub fn aria_expanded(mut self, value: bool) -> Self {
        self.expanded = Some(value);
        self
    }
    pub fn aria_selected(mut self, value: bool) -> Self {
        self.selected = Some(value);
        self
    }
    pub fn preview_state(mut self, value: PreviewState) -> Self {
        self.preview = value;
        self
    }
    pub fn corner_radius(mut self, value: Pixels) -> Self {
        self.radius = Some(value.max(px(0.)));
        self
    }
    pub fn accent(mut self, value: Hsla) -> Self {
        self.accent = Some(value);
        self
    }
    pub fn variant(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    pub fn on_click(
        mut self,
        click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(click));
        self
    }
    pub(crate) fn build(self, p: Palette) -> base::Button {
        crate::ButtonExt::with_feedback(self.face(p, None))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
    }

    // A popover trigger lets its parent own the pointer press.
    pub(super) fn trigger(mut self, w: &mut Window, cx: &mut App) -> base::Button {
        let mut response = Response::sample(
            &self.id,
            self.disabled || self.loading || self.preview == PreviewState::Disabled,
            w,
            cx,
        );
        if matches!(self.preview, PreviewState::Pressed | PreviewState::Hover) {
            response.hover = 1.;
        }
        if self.preview == PreviewState::Pressed {
            response.press = 1.;
        }
        if !self.disabled
            && !self.loading
            && self.preview != PreviewState::Disabled
            && (self.tooltip_placement.is_some() || self.tooltip_action.is_some())
            && let Some(text) = self.interaction.tooltip.take()
        {
            use gpui_kit::base::ElementExt as _;
            if self.text.is_empty() && self.interaction.accessible.is_none() {
                self.interaction.accessible = Some(text.clone());
            }
            let overlay = w.use_keyed_state((self.id.clone(), "button-tip"), cx, |_, _| {
                base::TooltipOverlay::new()
            });
            let bounds = Rc::new(std::cell::Cell::new(Bounds::default()));
            let position = bounds.clone();
            let tip = overlay.clone();
            let previous = self.on_hover.take();
            let delay = self.interaction.delay.take();
            let placement = self.tooltip_placement;
            let action = self.tooltip_action.take();
            self.on_hover = Some(Rc::new(move |over, w, cx| {
                if let Some(f) = &previous {
                    f(over, w, cx);
                }
                tip.update(cx, |tip, cx| {
                    if !*over {
                        tip.request_hide(w, cx);
                        return;
                    }
                    let text = text.clone();
                    let action = action.clone();
                    let mut request = base::TooltipRequest::new(bounds.get(), move |w, cx| {
                        Tooltip::new(text.clone())
                            .when_some(action.as_ref(), |t, (a, ctx)| {
                                t.action(a.as_ref(), ctx.as_deref())
                            })
                            .build(w, cx)
                    })
                    .with_offset(design::space::COMPACT);
                    if let Some(side) = placement {
                        request = request.with_placement(side);
                    }
                    if let Some(delay) = delay {
                        request = request.with_show_delay(delay);
                    }
                    tip.request_show(request, w, cx);
                });
            }));
            let hide = overlay.clone();
            return self
                .face(Palette::current(cx), Some(response))
                .on_prepaint(move |bounds, _, _| position.set(bounds))
                .capture_any_mouse_down(move |_, _, cx| hide.update(cx, |tip, cx| tip.hide(cx)))
                .child(div().absolute().child(overlay));
        }
        self.face(Palette::current(cx), Some(response))
    }

    pub(super) fn render_button(self, w: &mut Window, cx: &mut App) -> base::Button {
        // Stopping the down event to isolate the button from a clickable
        // ancestor also skips GPUI's automatic pointer focus.
        let focus =
            self.interaction.focus.clone().filter(|_| {
                !self.disabled && !self.loading && self.preview != PreviewState::Disabled
            });
        // With no handler the owning trigger (dialog, menu, etc.) needs
        // the press. Base still blocks disabled and loading buttons.
        if self.on_click.is_none() && focus.is_none() {
            return self.trigger(w, cx);
        }
        self.trigger(w, cx)
            .on_mouse_down(MouseButton::Left, move |_, w, cx| {
                if let Some(handle) = &focus {
                    handle.focus(w, cx);
                }
                cx.stop_propagation();
            })
    }

    fn face(self, mut p: Palette, response: Option<Response>) -> base::Button {
        let Self {
            preview,
            radius,
            accent,
            id,
            text,
            glyph,
            glyph_size,
            interaction,
            tooltip_placement: _,
            tooltip_action: _,
            on_hover,
            toggled,
            pressed_style,
            highlighted,
            outline,
            compact,
            caret,
            role,
            loading_icon,
            expanded,
            selected,
            tone,
            size,
            disabled,
            loading,
            on_click,
        } = self;
        let disabled = disabled || preview == PreviewState::Disabled;
        if let Some(color) = control_color(accent) {
            p.accent = color;
            p.on_accent = theme::accent_ink(color, p.dark);
        }
        let height = height(size);
        let small = height <= px(24.) || compact;
        let glyph_size = glyph_size.unwrap_or_else(|| crate::design::glyph::button(height));
        let clear = p.background.opacity(0.);
        let (bg, fg, border) = match tone {
            Tone::Plain => (p.control_face, p.ink, p.stroke),
            Tone::Accent => (p.accent, p.on_accent, clear),
            Tone::Danger => (p.danger, p.on_danger, clear),
            Tone::Ghost => (clear, p.ink, clear),
        };
        let (bg, fg, border) = if outline {
            let edge = match tone {
                Tone::Accent => p.accent,
                Tone::Danger => p.danger,
                _ => p.stroke_strong,
            };
            (clear, p.ink, edge)
        } else {
            (bg, fg, border)
        };
        let bg = if highlighted {
            bg.blend(p.accent.opacity(design::opacity::SELECTED))
        } else {
            bg
        };
        let icon_only = !caret && text.is_empty() && (glyph.is_some() || loading);
        let travel = response.as_ref().map_or(0., |r| r.press);
        #[cfg(feature = "ui-tests")]
        let selector = format!("button-{id}");
        #[cfg(feature = "ui-tests")]
        let label_selector = format!("button-label-{id}");
        let name = if !text.is_empty() {
            text.clone()
        } else if let Some(tip) = interaction
            .tooltip
            .as_ref()
            .filter(|tip| !tip.trim().is_empty())
        {
            tip.clone()
        } else if loading {
            labels().loading.into()
        } else {
            crate::i18n::icon_label(glyph.as_deref())
        };
        // Keep the action's accessible name stable. An icon-only spinner
        // already uses the loading label when no other name is available.
        let describe_loading = loading
            && interaction
                .accessible
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&name)
                != labels().loading;
        let button = Self::apply_interaction(base::Button::new(id), interaction, name)
            .when(describe_loading, |b| b.aria_description(labels().loading))
            .when_some(role, |b, role| b.role(role))
            .selected(highlighted)
            .when_some(toggled, |b, on| {
                b.aria_toggled(if on { Toggled::True } else { Toggled::False })
            })
            .when_some(expanded, |b, on| b.aria_expanded(on))
            .when_some(selected, |b, on| b.aria_selected(on));
        #[cfg(feature = "ui-tests")]
        let button = button.debug_selector(|| selector);
        let radius = radius.unwrap_or_else(crate::design::radius::control);
        let border_width = crate::design::border_width();
        let button = button
            .relative()
            .h(height)
            .when(icon_only, |b| b.w(height))
            .when(!icon_only, |b| {
                b.px(design::space::scaled(if small {
                    design::space::RELATED
                } else {
                    design::space::CONTROL
                }))
            })
            .flex_shrink_0()
            .gap(crate::design::space::scaled(if small {
                crate::design::space::COMPACT
            } else {
                crate::design::space::ICON_TEXT
            }))
            .rounded(radius)
            .when(
                !disabled && !loading && preview == PreviewState::Focus,
                |b| b.shadow(widgets::keyboard_outline(p)),
            )
            .border(border_width)
            .border_color(border)
            .bg(bg)
            .text_color(fg)
            .text_size(crate::design::typography::body())
            .whitespace_nowrap()
            .map(|button| {
                if disabled || loading {
                    return button;
                }
                let (over, down) = match tone {
                    _ if outline => (p.hover, p.press),
                    Tone::Plain => (p.control_hover, p.press),
                    Tone::Ghost => (p.hover, p.press),
                    Tone::Accent | Tone::Danger => theme::action_fills(bg, fg),
                };
                let down_ink = if matches!(tone, Tone::Plain | Tone::Ghost) {
                    p.muted
                } else {
                    fg
                };
                if let Some(response) = response {
                    let hover = response.hover;
                    let press = response.press;
                    let glow = (hover - press).max(0.);
                    let over = if tone == Tone::Plain {
                        p.face.blend(over)
                    } else {
                        over
                    };
                    response
                        .bind_hover(button, on_hover)
                        .bg(theme::mix(theme::mix(bg, over, hover), down, press))
                        .text_color(theme::mix(fg, down_ink, press))
                        .when(tone == Tone::Plain, |b| {
                            b.border_color(theme::mix(border, p.stroke_strong, hover * 0.7))
                        })
                        .when(
                            tone != Tone::Ghost
                                && glow > 0.
                                && !theme::ThemeStyle::current().high_contrast,
                            |b| b.shadow(crate::design::elevation::hovered(p.dark, glow)),
                        )
                } else {
                    button
                        .hover(move |s| s.bg(over))
                        .active(move |s| s.bg(down).text_color(down_ink))
                }
            })
            .when_some(
                pressed_style.filter(|_| !disabled && !loading),
                |b, style| b.active(move |_| *style),
            )
            .when(tone == Tone::Plain && !outline, |b| {
                b.child(control_edge_for(&p, radius, border_width))
            })
            .when(loading, |b| {
                // The About action replaces the refresh glyph in place. Keep the
                // original icon slot so the label and button edges stay put.
                let slot = glyph_size;
                let color = match tone {
                    Tone::Plain | Tone::Ghost => p.accent,
                    Tone::Accent | Tone::Danger => fg,
                };
                b.child(
                    div()
                        .debug_selector(|| "loading-slot".into())
                        .size(slot)
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(match loading_icon {
                            Some(name) => crate::icon(&name, color).size(slot).into_any_element(),
                            None => Spinner::new("loading")
                                .color(color)
                                .with_size(slot.min(crate::design::glyph::INLINE))
                                .into_any_element(),
                        }),
                )
            })
            .when_some(glyph.filter(|_| !loading), |b, name| {
                crate::icon_motion::action_icon(b, name, fg, glyph_size, !disabled)
            })
            .when(!text.is_empty(), |b| {
                // The base button uses a 1em line. A 13px line in a 32px face
                // snaps half a pixel upward before the glyph baseline is rounded.
                let label = div()
                    .relative()
                    .top(px(travel))
                    .line_height(theme::line_height());
                #[cfg(feature = "ui-tests")]
                let label = label.debug_selector(|| label_selector);
                b.child(label.child(text))
            })
            .when(caret, |b| {
                b.child(crate::icon("ChevronDown", fg).size(design::glyph::SMALL))
            });
        button
            .disabled(disabled || loading)
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .when(disabled, |b| b.opacity(crate::design::opacity::DISABLED))
            .when_some(on_click, |b, click| {
                b.on_click(move |ev, w, cx| click(ev, w, cx))
            })
    }
}
impl RenderOnce for Button {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_button(w, cx)
    }
}

#[derive(IntoElement)]
pub struct Switch {
    interaction: Interaction,
    color: Option<Hsla>,
    label_side: Option<gpui_kit::component::Side>,
    id: ElementId,
    name: SharedString,
    value: bool,
    show_label: bool,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    on_change: Option<Callback<bool>>,
}
interaction_api!(Switch, base::Button);
impl Switch {
    pub fn on_click(self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            name: "".into(),
            interaction: Interaction::default(),
            color: None,
            label_side: None,
            value: false,
            show_label: false,
            size: ControlSize::Medium,
            disabled: false,
            on_change: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.name = label.into();
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.value = checked;
        self
    }
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }
    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }
    /// Show the localized state on the logical start or end of the track.
    pub fn label_side(mut self, side: gpui_kit::component::Side) -> Self {
        self.show_label = true;
        self.label_side = Some(side);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
    pub(crate) fn build(self, window: &mut Window, cx: &mut App) -> AnyElement {
        let mut p = Palette::current(cx);
        let Self {
            interaction,
            color,
            label_side,
            id,
            name,
            value,
            disabled,
            size,
            on_change,
            show_label,
        } = self;
        if let Some(color) = control_color(color) {
            p.accent = color;
            p.on_accent = theme::accent_ink(color, p.dark);
        }
        let scale = f32::from(height(size)) / 32.;
        let unit = |n| px(n * scale);
        let offset = crate::motion::transition(
            (id.clone(), "thumb"),
            if value { 20f32 } else { 0. },
            crate::design::timing::CONTROL,
            window,
            cx,
        );
        let response = Response::sample(&id, disabled, window, cx);
        let hover = response.hover;
        let press = response.press;
        let on = (offset / 20.).clamp(0., 1.);
        let thumb = theme::mix(p.muted, p.on_accent, on);
        let (over, down) = theme::action_fills(p.accent, p.on_accent);
        let track = theme::mix(
            p.hover.opacity(hover),
            theme::mix(theme::mix(p.accent, over, hover), down, press),
            on,
        );
        let slot = (unit(20.) - design::border_width() * 2.).max(px(0.));
        let button = response
            .bind(Self::apply_interaction(
                base::Button::new(id),
                interaction,
                name,
            ))
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .role(Role::Switch)
            .selected(value)
            .aria_toggled(if value { Toggled::True } else { Toggled::False })
            .relative()
            .w(unit(40.))
            .h(unit(20.))
            .flex_shrink_0()
            .rounded(unit(10.))
            .border(crate::design::border_width())
            .border_color(theme::mix(p.muted, p.accent, on))
            .bg(track)
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(unit(if base::LayoutDirection::global(cx).is_rtl() {
                        20. - offset
                    } else {
                        offset
                    }))
                    .w(slot)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .id("switch-thumb")
                            .debug_selector(|| "switch-thumb".into())
                            .w(unit(12. + 2. * hover + 3. * press).min(slot))
                            .h(unit(12. + 2. * hover).min(slot))
                            .rounded_full()
                            .bg(thumb),
                    ),
            )
            .disabled(disabled)
            .when(disabled, |b| b.opacity(design::opacity::DISABLED))
            .when_some(on_change, |b, change| {
                b.on_click(move |_, w, cx| change(&!value, w, cx))
            })
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());
        if !show_label {
            return button.into_any_element();
        }
        let after = label_side.is_some_and(|side| {
            matches!(side, gpui_kit::component::Side::Right)
                != base::LayoutDirection::global(cx).is_rtl()
        });
        labeled_switch(button.into_any_element(), value, p, after)
    }
}
impl RenderOnce for Switch {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.build(w, cx)
    }
}
pub(crate) fn with_label(switch: AnyElement, value: bool, p: Palette) -> AnyElement {
    labeled_switch(switch, value, p, false)
}
fn labeled_switch(switch: AnyElement, value: bool, p: Palette, after: bool) -> AnyElement {
    div()
        .flex()
        .when(after, |d| d.flex_row_reverse())
        .items_center()
        .gap(crate::design::space::scaled(crate::design::space::RELATED))
        .flex_shrink_0()
        .child(
            div()
                .min_w(px(26.))
                .flex()
                .justify_end()
                .text_color(p.muted)
                .child(if value { labels().on } else { labels().off }),
        )
        .child(switch)
        .into_any_element()
}
