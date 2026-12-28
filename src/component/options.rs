//! Selection controls. GPUI Base owns focus traversal and activation.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::icon;
use crate::theme;
pub use base::RadioGroup;
use gpui_kit::component::slider as kit_slider;
pub use kit_slider::{SliderEvent, SliderState, SliderValue};

#[derive(IntoElement)]
pub struct Checkbox {
    role: Option<Role>,
    interaction: Interaction,
    id: ElementId,
    label: SharedString,
    checked: bool,
    mixed: bool,
    list_row: bool,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    change: Option<Callback<bool>>,
}

/// Place related buttons in a RadioGroup for a single tab stop and arrow navigation.
#[derive(IntoElement)]
pub struct Radio {
    interaction: Interaction,
    id: ElementId,
    label: SharedString,
    checked: bool,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    change: Option<Callback<bool>>,
}

macro_rules! choice_api {
    ($kind:ident $(, $field:ident)*) => {
        impl $kind {
    pub fn on_click(self, f:impl Fn(&bool,&mut Window,&mut App)+'static)->Self{self.on_change(f)}

            pub fn new(id: impl Into<ElementId>) -> Self {
                Self { interaction: Interaction::default(), id: id.into(), label: "".into(), checked: false, $($field: Default::default(),)*
                    size: ControlSize::Medium, disabled: false, change: None }
            }
            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                self.label = label.into();
                self
            }
            pub fn checked(mut self, value: bool) -> Self {
                self.checked = value;
                self
            }
            pub fn on_change(mut self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
                self.change = Some(Rc::new(callback));
                self
            }
        }
    };
}
choice_api!(Checkbox, mixed, list_row, role);
choice_api!(Radio);
interaction_api!(Checkbox, base::Checkbox);
interaction_api!(Radio, base::Radio);

impl Checkbox {
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }
    /// Use a full-width hit target with a persistent selection in a list.
    pub(super) fn list_row(mut self) -> Self {
        self.list_row = true;
        self
    }

    /// Activation of a mixed value requests true.
    pub fn indeterminate(mut self, mixed: bool) -> Self {
        self.mixed = mixed;
        self
    }
}

fn selection(id: &ElementId, active: bool, w: &mut Window, cx: &mut App) -> f32 {
    crate::motion::transition(
        (id.clone(), "selection"),
        f32::from(active),
        crate::design::timing::CONTROL,
        w,
        cx,
    )
}
// Blend selection and pointer feedback independently. A hover style on the
// indicator would override every intermediate frame while clicking its label.
fn fill(p: Palette, t: f32, response: &action::Response) -> Hsla {
    let off = theme::mix(p.hover.opacity(response.hover), p.press, response.press);
    let (over, down) = theme::action_fills(p.accent, p.on_accent);
    let on = theme::mix(
        theme::mix(p.accent, over, response.hover),
        down,
        response.press,
    );
    theme::mix(off, on, t)
}
impl RenderOnce for Checkbox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let h = height(self.size);
        let side = (h * (17. / 32.)).clamp(px(13.), px(23.));
        let on = self.checked || self.mixed;
        let mixed = crate::motion::transition(
            (self.id.clone(), "mixed"),
            f32::from(self.mixed),
            crate::design::timing::CONTROL,
            w,
            cx,
        );
        let t = selection(&self.id, on, w, cx);
        let response = action::Response::sample(&self.id, self.disabled, w, cx);
        let face = div()
            .id("indicator")
            .size(side)
            .flex_shrink_0()
            // Keep the square indicator distinct from a radio at large theme radii.
            .rounded(design::radius::control().min(design::radius::CONTROL))
            .border_1()
            .border_color(theme::mix(p.muted, p.accent, t))
            .bg(fill(p, t, &response))
            .flex()
            .items_center()
            .justify_center()
            .when(t > 0., |d| {
                d.child(
                    div()
                        .opacity(t)
                        .flex()
                        .items_center()
                        .justify_center()
                        .size(side)
                        .relative()
                        .when(mixed > 0., |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .w(side * (0.58 * mixed))
                                    .h(px(2.))
                                    .rounded_full()
                                    .bg(p.on_accent.opacity(mixed)),
                            )
                        })
                        .when(mixed < 1., |d| {
                            d.child(
                                icon("CheckIcon", p.on_accent.opacity(1. - mixed))
                                    .size(side * (0.55 + 0.16 * t)),
                            )
                        }),
                )
            });
        response
            .bind(Self::apply_interaction(
                base::Checkbox::new(self.id).when_some(self.role, |c, r| c.role(r)),
                self.interaction,
                self.label.clone(),
            ))
            .checked(self.checked)
            .indeterminate(self.mixed)
            .disabled(self.disabled)
            .flex()
            .when(base::LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .items_center()
            .min_h(h)
            .gap(design::space::scaled(design::space::RELATED))
            .rounded(design::radius::control())
            .line_height(theme::line_height())
            .text_size(design::typography::body())
            .text_color(p.ink)
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .when(self.list_row, |b| {
                b.min_w_0()
                    .w_full()
                    .px(design::space::scaled(design::space::RELATED))
                    .when(!self.disabled, |b| widgets::row_highlight(b, p, on, None))
            })
            .child(face)
            .when(!self.label.is_empty(), |d| {
                if self.list_row {
                    d.child(div().min_w_0().truncate().child(self.label))
                } else {
                    d.child(self.label)
                }
            })
            .when_some(self.change, |d, f| {
                d.on_change(move |state, _, w, cx| {
                    f(&(state == base::CheckboxState::Checked), w, cx)
                })
            })
    }
}
impl RenderOnce for Radio {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let h = height(self.size);
        let side = (h * (18. / 32.)).clamp(px(14.), px(24.));
        let t = selection(&self.id, self.checked, w, cx);
        let response = action::Response::sample(&self.id, self.disabled, w, cx);
        let face = div()
            .id("indicator")
            .size(side)
            .flex_shrink_0()
            .rounded_full()
            .border_1()
            .border_color(theme::mix(p.muted, p.accent, t))
            .bg(fill(p, t, &response))
            .flex()
            .items_center()
            .justify_center()
            .when(t > 0., |d| {
                d.child(
                    div()
                        .id("radio-dot")
                        .rounded_full()
                        .bg(p.on_accent)
                        .debug_selector(|| "radio-dot".into())
                        .size(side * (t * (0.46 + 0.07 * response.hover - 0.16 * response.press))),
                )
            });
        response
            .bind(Self::apply_interaction(
                base::Radio::new(self.id),
                self.interaction,
                self.label.clone(),
            ))
            .checked(self.checked)
            .disabled(self.disabled)
            .flex()
            .when(base::LayoutDirection::global(cx).is_rtl(), |d| {
                d.flex_row_reverse()
            })
            .items_center()
            .min_h(h)
            .gap(design::space::scaled(design::space::RELATED))
            .rounded(design::radius::control())
            .line_height(theme::line_height())
            .text_size(design::typography::body())
            .text_color(p.ink)
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(face)
            .when(!self.label.is_empty(), |d| d.child(self.label))
            .when_some(self.change, |d, f| {
                d.on_change(move |value, _, w, cx| f(&value, w, cx))
            })
    }
}

/// A value or interval. SliderState owns bounds, step, keyboard and dragging.
#[derive(IntoElement)]
pub struct Slider {
    state: Entity<SliderState>,
    accessibility_id: Option<SharedString>,
    axis: Axis,
    reverse: bool,
    tab_stop: bool,
    tab_index: isize,
    label: SharedString,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    change: Option<Callback<SliderValue>>,
    release: Option<Callback<SliderValue>>,
}
impl Slider {
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }
    pub fn new(state: &Entity<SliderState>) -> Self {
        Self {
            state: state.clone(),
            accessibility_id: None,
            axis: Axis::Horizontal,
            reverse: false,
            tab_stop: true,
            tab_index: 0,
            label: labels().slider.into(),
            disabled: false,
            size: ControlSize::Medium,
            change: None,
            release: None,
        }
    }
    pub fn horizontal(mut self) -> Self {
        self.axis = Axis::Horizontal;
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
    /// Use the parent's available height, with the minimum at the bottom.
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }
    /// Fill from the thumb to the maximum. Values and keyboard direction stay
    /// unchanged. Range sliders always fill between the two thumbs.
    pub fn reverse(mut self) -> Self {
        self.reverse = true;
        self
    }
    pub fn tab_stop(mut self, enabled: bool) -> Self {
        self.tab_stop = enabled;
        self
    }
    pub fn tab_index(mut self, index: isize) -> Self {
        self.tab_index = index;
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn on_change(
        mut self,
        callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(callback));
        self
    }
    pub fn on_release(
        mut self,
        callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.release = Some(Rc::new(callback));
        self
    }
}
impl RenderOnce for Slider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        watch_event(
            &self.state,
            "slider-events",
            move |event: &SliderEvent, w, cx| {
                let (cb, value) = match event {
                    SliderEvent::Change(v) => (&self.change, v),
                    SliderEvent::Release(v) => (&self.release, v),
                };
                if let Some(f) = cb {
                    f(value, w, cx);
                }
            },
            w,
            cx,
        );
        let vertical = self.axis == Axis::Vertical;
        let inset = design::space::scaled(design::space::FIELD);
        div()
            .when_else(
                vertical,
                |d| d.flex_col().h_full().w(height(self.size)).py(inset),
                |d| d.w_full().h(height(self.size)).px(inset),
            )
            .flex()
            .items_center()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(
                kit_slider::Slider::new(&self.state)
                    .when_some(self.accessibility_id, |d, id| d.accessibility_id(id))
                    .when(vertical, |s| s.vertical().h_full())
                    .when(self.reverse, |s| s.reverse())
                    .tab_stop(self.tab_stop)
                    .tab_index(self.tab_index)
                    .disabled(self.disabled)
                    .accessibility_label(self.label)
                    .bg(p.accent)
                    .text_color(p.accent),
            )
    }
}
