//! Compact values and visible-only animation.
use super::*;
use std::time::Duration;
use std::{
    panic::{RefUnwindSafe, UnwindSafe},
    sync::Arc,
};

#[derive(IntoElement)]
pub struct Keycaps {
    appearance: bool,
    outline: bool,
    binding: Option<Kbd>,
    keys: Vec<SharedString>,
    off: bool,
    flash: f32,
    pub(super) size: ControlSize,
}
impl Keycaps {
    pub fn label(text: impl Into<SharedString>) -> Self {
        Self::new([text])
    }
    pub fn appearance(mut self, enabled: bool) -> Self {
        self.appearance = enabled;
        self
    }
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }
    pub fn format(stroke: &Keystroke) -> String {
        Kbd::format(stroke)
    }
    fn binding(key: Kbd) -> Self {
        let mut caps = Self::new(Vec::<SharedString>::new());
        caps.binding = Some(key);
        caps
    }
    pub fn binding_for_action(
        action: &dyn Action,
        context: Option<&str>,
        w: &Window,
    ) -> Option<Self> {
        Kbd::binding_for_action(action, context, w).map(Self::binding)
    }
    pub fn binding_for_action_in(
        action: &dyn Action,
        focus: &FocusHandle,
        w: &Window,
    ) -> Option<Self> {
        Kbd::binding_for_action_in(action, focus, w).map(Self::binding)
    }
    pub fn global_binding_for_action(action: &dyn Action, w: &Window) -> Option<Self> {
        Kbd::global_binding_for_action(action, w).map(Self::binding)
    }

    pub fn new(keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        Self {
            keys: keys.into_iter().map(Into::into).collect(),
            off: false,
            appearance: true,
            outline: false,
            binding: None,
            flash: 0.,
            size: ControlSize::Medium,
        }
    }
    pub fn inactive(mut self, off: bool) -> Self {
        self.off = off;
        self
    }
    pub fn flash(mut self, value: f32) -> Self {
        self.flash = value.clamp(0., 1.);
        self
    }
    pub(crate) fn build(self, p: Palette) -> AnyElement {
        let Self {
            keys,
            appearance,
            outline,
            binding,
            off,
            flash,
            size,
        } = self;
        if let Some(key) = binding {
            return key
                .appearance(appearance)
                .when(outline, |k| k.outline())
                .when(off, |k| k.opacity(crate::design::opacity::DISABLED))
                .into_any_element();
        }
        let tint = move |rest: Hsla| {
            if flash > 0. {
                rest.blend(p.accent.opacity(flash))
            } else {
                rest
            }
        };
        let caps = div()
            .flex()
            .items_center()
            .gap(crate::design::space::scaled(crate::design::space::COMPACT))
            .children(keys.iter().map(|key| {
                div()
                    .px(crate::design::space::scaled(crate::design::space::RELATED))
                    .py(crate::design::space::scaled(crate::design::space::TIGHT))
                    .when(appearance, |d| {
                        d.border_1().when(!outline, |d| d.border_b_2())
                    })
                    .when(off, |d| d.border_dashed())
                    .border_color(tint(p.stroke_strong))
                    .rounded(crate::design::radius::control())
                    .when(appearance && !outline, |d| d.bg(p.control_face))
                    .text_size(crate::design::typography::compact_label(
                        size,
                        crate::design::typography::caption(),
                    ))
                    .text_color(tint(if off { p.muted } else { p.ink }))
                    .whitespace_nowrap()
                    .child(key.clone())
            }));
        caps.into_any_element()
    }
}
impl RenderOnce for Keycaps {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.build(Palette::current(cx))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Neutral,
    Success,
    Warning,
    Error,
    Busy,
}

#[derive(IntoElement)]
pub struct StatusPill {
    text: SharedString,
    status: Status,
    pub(super) size: ControlSize,
}
impl StatusPill {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            text: label.into(),
            status: Status::Neutral,
            size: ControlSize::Medium,
        }
    }
    pub fn variant(mut self, status: Status) -> Self {
        self.status = status;
        self
    }
    /// Turn this pill into a keyboard-accessible action. The hit area and
    /// feedback inherit the capsule shape at every size.
    pub fn button(self, id: impl Into<ElementId>) -> base::Button {
        use crate::ButtonExt;
        base::Button::new(id)
            .accessibility_label(self.text.clone())
            .rounded_full()
            .child(self)
            .with_feedback()
    }
}
impl RenderOnce for StatusPill {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self { text, status, size } = self;
        let scale = f32::from(height(size)) / 32.;
        let p = Palette::for_inset(w, cx);
        let color = match status {
            Status::Success => p.success,
            Status::Warning => p.warning,
            Status::Error => p.danger,
            Status::Busy => p.accent,
            Status::Neutral => p.faint,
        };
        div()
            .flex()
            .items_center()
            .gap(crate::design::space::scaled(crate::design::space::RELATED))
            .h(px(26.) * scale)
            .px(crate::design::space::inside(crate::design::space::CONTROL))
            .flex_shrink_0()
            .border(crate::design::border_width())
            .border_color(p.stroke)
            .rounded(px(13.) * scale)
            .bg(p.layer_strong)
            .text_size(crate::design::typography::compact_label(
                size,
                crate::design::typography::caption(),
            ))
            .text_color(p.ink)
            .whitespace_nowrap()
            .child(if status == Status::Busy {
                Spinner::new("busy")
                    .color(p.accent)
                    .with_size(px(10.))
                    .into_any_element()
            } else {
                div()
                    .size(px(8.) * scale)
                    .rounded_full()
                    .bg(color)
                    .into_any_element()
            })
            .child(text)
            .into_any_element()
    }
}

type Ease = Arc<dyn Fn(f32) -> f32 + Send + Sync + UnwindSafe + RefUnwindSafe>;

/// An indeterminate progress ring. Offscreen, stopped and reduced-motion
/// instances do not ask GPUI for frames.
#[derive(IntoElement)]
pub struct Spinner {
    icon: Option<gpui_kit::component::Icon>,
    easing: Option<Ease>,
    id: ElementId,
    pub(super) size: ControlSize,
    color: Option<Hsla>,
    running: bool,
}
impl Spinner {
    pub fn icon(mut self, icon: impl Into<gpui_kit::component::Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn ease(
        mut self,
        f: impl Fn(f32) -> f32 + Send + Sync + UnwindSafe + RefUnwindSafe + 'static,
    ) -> Self {
        self.easing = Some(Arc::new(f));
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: ControlSize::Medium,
            color: None,
            running: true,
            icon: None,
            easing: None,
        }
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }
}
const SPIN_PERIOD: Duration = crate::design::timing::SPIN;

fn arc_start(elapsed: Duration) -> f32 {
    let turns = (elapsed.as_secs_f64() / SPIN_PERIOD.as_secs_f64()).fract() as f32;
    (turns - 0.25) * std::f32::consts::TAU
}

impl RenderOnce for Spinner {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = control_color(self.color).unwrap_or_else(|| Palette::current(cx).accent);
        let track = color.opacity(crate::design::opacity::TRACK);
        let size = match self.size {
            ControlSize::Size(s) => f32::from(s).max(6.),
            other => f32::from(height(other)) * 0.625,
        };
        if let Some(icon) = self.icon {
            if !self.running || cx.reduce_motion() {
                return icon
                    .size(px(size))
                    .text_color(color)
                    .when(!self.running, |i| {
                        i.opacity(crate::design::opacity::DISABLED)
                    })
                    .into_any_element();
            }
            return spinner::Spinner::new()
                .icon(icon)
                .color(color)
                .with_size(px(size))
                .when_some(self.easing, |s, f| s.ease(move |t| f(t)))
                .into_any_element();
        }
        let clock = crate::motion::LoopClock::new(&self.id, self.running, w, cx);
        div()
            .id(self.id)
            .size(px(size))
            .flex_shrink_0()
            .when(!self.running, |d| {
                d.opacity(crate::design::opacity::DISABLED)
            })
            .child(
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        if !bounds.intersects(&window.content_mask().bounds) {
                            return;
                        }
                        let elapsed = clock.elapsed(window, cx).unwrap_or_default();
                        // The centre of an odd physical diameter is a half pixel.
                        // Snap opposite edges instead of biasing the circle to one side.
                        let lo = window.pixel_snap_point(bounds.origin);
                        let hi = window.pixel_snap_point(point(bounds.right(), bounds.bottom()));
                        let diameter = (hi.x - lo.x).min(hi.y - lo.y);
                        let half = diameter * 0.5;
                        let center = lo + point(half, half);
                        let stroke = window.pixel_snap(px((size / 8.).max(1.5)));
                        // The track is a single circular border. Only the rotating
                        // quarter arc needs tessellation, even at high refresh rates.
                        window.paint_quad(gpui_kit::quad(
                            Bounds::new(lo, gpui_kit::size(diameter, diameter)),
                            half,
                            transparent_black(),
                            stroke,
                            track,
                            gpui_kit::BorderStyle::Solid,
                        ));
                        let radius = half - stroke * 0.5;
                        let angle = self.easing.as_ref().map_or_else(
                            || arc_start(elapsed),
                            |ease| {
                                let phase = (elapsed.as_secs_f64() / SPIN_PERIOD.as_secs_f64())
                                    .fract() as f32;
                                (ease(phase).clamp(0., 1.) - 0.25) * std::f32::consts::TAU
                            },
                        );
                        let (sin, cos) = angle.sin_cos();
                        let mut arc = PathBuilder::stroke(stroke);
                        arc.move_to(center + point(radius * cos, radius * sin));
                        arc.arc_to(
                            point(radius, radius),
                            px(0.),
                            false,
                            true,
                            center + point(-radius * sin, radius * cos),
                        );
                        if let Ok(path) = arc.build() {
                            window.paint_path(path, color);
                        }
                    },
                )
                .size_full(),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, arc_start};
    #[test]
    fn loading_arc_advances_clockwise_once_per_800_ms() {
        let angle = |ms| arc_start(Duration::from_millis(ms));
        for ms in [0, 200, 400, 600] {
            let quarter = std::f32::consts::FRAC_PI_2;
            let expected = (ms as f32 / 200. - 1.) * quarter;
            assert!((angle(ms) - expected).abs() < 0.0001);
            assert_eq!(angle(ms), angle(ms + 800));
        }
    }
}
