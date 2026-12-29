//! Keyed segmented controls. The measurement cache belongs to this element only.
use super::*;
use crate::design;
use crate::theme;
use gpui_kit::base::ElementExt;
use std::{
    cell::Cell,
    cell::RefCell,
    time::{Duration, Instant},
};
use widgets::tooltip;
const SLIDE: Duration = crate::design::timing::NAVIGATION;

pub struct Segment {
    key: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    accessible: Option<SharedString>,
    pub(super) disabled: bool,
}
impl Segment {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            accessible: None,
            disabled: false,
        }
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }
    /// A localized action name for assistive technology and icon-only tooltips.
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessible = Some(label.into());
        self
    }
    pub fn disabled(self, value: bool) -> Self {
        Disableable::disabled(self, value)
    }
}
#[derive(Default)]
struct State {
    left: Rc<Cell<Pixels>>,
    slide: Rc<RefCell<Slide>>,
}
#[derive(IntoElement)]
pub struct Segments {
    id: ElementId,
    items: Vec<Segment>,
    selected: Option<SharedString>,
    full_width: bool,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    on_change: Option<Callback<SharedString>>,
}
impl Segments {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            selected: None,
            full_width: false,
            disabled: false,
            size: ControlSize::Medium,
            on_change: None,
        }
    }
    /// Append items in their display order, preserving their stable keys.
    pub fn items(mut self, items: impl IntoIterator<Item = Segment>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn item(mut self, item: Segment) -> Self {
        self.items.push(item);
        self
    }
    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }
    /// Fill the available width and divide it equally among the options.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(f));
        self
    }
}
/// Only the selected item needs a measurement. Reversals start at the
/// interpolated position, not the previous destination.
type Slot = (f32, f32);
#[derive(Default)]
struct Slide {
    key: Option<SharedString>,
    to: Option<Slot>,
    from: Option<(Instant, Slot)>,
}
impl Slide {
    fn position(&mut self, now: Instant, reduce: bool) -> Option<Slot> {
        let to = self.to?;
        let Some((at, from)) = self.from else {
            return Some(to);
        };
        let elapsed = crate::motion::elapsed(now.saturating_duration_since(at));
        if reduce || elapsed >= SLIDE {
            self.from = None;
            return Some(to);
        }
        let t = theme::ease_move(elapsed.as_secs_f32() / SLIDE.as_secs_f32());
        Some((from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t))
    }
    fn measure(&mut self, key: SharedString, to: Slot, now: Instant, reduce: bool) -> bool {
        let changed = self.key.as_ref() != Some(&key);
        if !changed && self.to == Some(to) {
            return false;
        }
        self.from = if changed && !reduce {
            self.position(now, false)
                .filter(|&old| old != to)
                .map(|old| (now, old))
        } else {
            None
        };
        self.to = Some(to);
        self.key = Some(key);
        true
    }
}

impl RenderOnce for Segments {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id;
        let state = w.use_keyed_state((id.clone(), "segments"), cx, |_, _| State::default());
        let state = state.read(cx);
        let p = Palette::for_inset(w, cx);
        let left = state.left.clone();
        let selected = self
            .selected
            .filter(|key| self.items.iter().any(|s| s.key == *key))
            .or_else(|| self.items.first().map(|s| s.key.clone()))
            .unwrap_or_default();

        let mut slide = state.slide.borrow_mut();
        if self.items.is_empty() {
            *slide = Slide::default();
        }
        let to = slide.position(cx.background_executor().now(), cx.reduce_motion());
        if slide.from.is_some() {
            crate::motion::request_frame(w, cx);
        }
        drop(slide);
        let border = design::border_width();
        let inset = design::space::scaled(design::space::HAIRLINE);
        let ring = design::space::HAIRLINE;
        let row = height(self.size);
        let content = (row - (inset + border) * 2.).max(design::typography::body());
        let radius = design::radius::nested(design::radius::group(), border + inset);
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let mut track = base::Tabs::new(id)
            .relative()
            .flex()
            .when(self.full_width, |d| d.w_full().min_w_0())
            .when(rtl, |d| d.flex_row_reverse())
            .items_center()
            .gap(inset)
            .p(inset)
            .flex_shrink_0()
            .border(border)
            .border_color(p.stroke)
            .rounded(crate::design::radius::group())
            .bg(p.layer)
            // The track's padding box, the frame the sliding selection is placed
            // in: `on_prepaint` would measure from where its probe happens to sit.
            .child({
                let left = left.clone();
                canvas(move |bounds, _, _| left.set(bounds.left()), |_, _, _, _| {})
                    .absolute()
                    .inset_0()
            });
        if let Some((x, width)) = to {
            // Keep the stroke inside the measured tab so the selection and
            // hover faces have identical bounds. Snap both edges at fractional DPI.
            let right = w.pixel_snap(px(x + width));
            let x = w.pixel_snap(px(x));
            let pill = div()
                .debug_selector(|| "segment-selection".into())
                .absolute()
                .top(inset)
                .bottom(inset)
                .left(x)
                .w((right - x).max(px(0.)))
                .rounded(radius)
                .border(ring)
                .border_color(if theme::ThemeStyle::current().high_contrast {
                    p.ink
                } else {
                    p.stroke
                })
                .child(
                    div()
                        .size_full()
                        .rounded(design::radius::nested(radius, ring))
                        .bg(p.control_checked),
                )
                .when(
                    p.control_checked.a >= 1. && !theme::ThemeStyle::current().high_contrast,
                    |pill| pill.shadow(crate::design::elevation::selected()),
                );

            track = track.child(pill);
        }
        let count = self.items.len();
        for (
            index,
            Segment {
                key,
                label: name,
                icon: glyph,
                accessible,
                disabled: inert,
            },
        ) in self.items.into_iter().enumerate()
        {
            let change = self.on_change.clone();
            let disabled = self.disabled || inert;
            let chosen = selected == key;
            let icon_only = name.is_empty();

            let accessible = accessible
                .filter(|label| !label.trim().is_empty())
                .unwrap_or_else(|| {
                    if icon_only {
                        crate::i18n::icon_label(glyph.as_deref())
                    } else {
                        name.clone()
                    }
                });
            let color = if chosen { p.ink } else { p.muted };
            let hover = p.hover;
            let ink = p.ink;
            // An option drawn as its icon alone names itself in a tooltip.
            let tip = icon_only.then(|| accessible.clone());
            track = track.child(
                base::Tab::new(key.clone())
                    .set_position(index + 1, count)
                    .relative()
                    .selected(chosen)
                    .debug_selector({
                        let key = key.clone();
                        move || format!("segment-{key}")
                    })
                    .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                    .disabled(disabled)
                    .when(disabled, |b| b.opacity(crate::design::opacity::DISABLED))
                    .h(content)
                    .when(self.full_width, |b| b.flex_1().min_w_0())
                    .px(design::space::scaled(if icon_only {
                        design::space::RELATED
                    } else {
                        design::space::FIELD
                    }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(crate::design::space::scaled(
                        crate::design::space::ICON_TEXT,
                    ))
                    .rounded(radius)
                    .text_size(crate::design::typography::body())
                    .line_height(theme::line_height())
                    .whitespace_nowrap()
                    .text_color(color)
                    .when_some(tip, |b, tip| {
                        b.tooltip(move |window, cx| tooltip(tip.clone(), window, cx))
                    })
                    // Before the first layout there is no pill yet: paint the choice itself.
                    .when(chosen && to.is_none(), |b| b.bg(p.control_checked))
                    .when(!chosen && !disabled, |b| {
                        b.hover(move |s| s.bg(hover).text_color(ink))
                            .active(move |s| s.bg(p.press))
                    })
                    .accessibility_label(accessible)
                    .when_some(glyph, |b, glyph| {
                        crate::icon_motion::action_icon(
                            b,
                            glyph,
                            color,
                            design::glyph::button(row).min(content),
                            !chosen && !disabled,
                        )
                    })
                    .when(!icon_only, |b| {
                        b.child(
                            div()
                                .debug_selector(|| format!("segment-label-{key}"))
                                .when(self.full_width, |d| d.min_w_0().truncate())
                                .child(name),
                        )
                    })
                    .when(chosen, |b| {
                        let slide = state.slide.clone();
                        let left = left.clone();
                        let key = key.clone();
                        b.on_prepaint(move |bounds, w, cx| {
                            let slot = (
                                f32::from(bounds.left() - left.get()),
                                f32::from(bounds.size.width),
                            );
                            if slide.borrow_mut().measure(
                                key.clone(),
                                slot,
                                cx.background_executor().now(),
                                cx.reduce_motion(),
                            ) {
                                let view = w.current_view();
                                w.defer(cx, move |_, cx| cx.notify(view));
                            }
                        })
                    })
                    .on_click(move |_, w, cx| {
                        if let Some(callback) = &change {
                            callback(&key, w, cx);
                        }
                    }),
            );
        }
        track.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{Instant, SLIDE, Slide};
    #[test]
    fn reversal_is_continuous_and_reduced_motion_settles() {
        let mut slide = Slide::default();
        let start = Instant::now();
        slide.measure("a".into(), (0., 20.), start, false);
        slide.measure("b".into(), (100., 60.), start, false);
        let mid = start + SLIDE / 3;
        let current = slide.position(mid, false);
        slide.measure("a".into(), (0., 20.), mid, false);
        assert_eq!(slide.position(mid, false), current);
        assert_eq!(slide.position(mid, true), Some((0., 20.)));
        assert!(slide.from.is_none());
    }
}
