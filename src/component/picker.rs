//! Keep calendar, palette, keyboard handling and values in the caller's GPUI Kit state.
use super::*;
use crate::design;
use crate::i18n::labels;
pub use color_picker::{ColorPickerEvent, ColorPickerState};
pub use date_picker::{DatePickerEvent, DatePickerState, DateRangePreset, DateRangePresetValue};
use gpui_kit::component::{Colorize as _, color_picker, date_picker};

mod palette;

/// The same trigger works for a single date or a range.
#[derive(IntoElement)]
pub struct DatePicker {
    appearance: bool,
    state: Entity<DatePickerState>,
    change: Option<Callback<DatePickerEvent>>,
    picker: date_picker::DatePicker,
    label: Option<SharedString>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl DatePicker {
    pub fn appearance(mut self, visible: bool) -> Self {
        self.appearance = visible;
        self
    }
    pub fn cleanable(self, enabled: bool) -> Self {
        self.clearable(enabled)
    }

    pub fn new(state: &Entity<DatePickerState>) -> Self {
        Self {
            state: state.clone(),
            change: None,
            picker: date_picker::DatePicker::new(state),
            appearance: true,
            label: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }

    pub fn placeholder(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.picker = self.picker.placeholder(label.clone());
        self.label = Some(label);
        self
    }

    pub fn number_of_months(mut self, count: usize) -> Self {
        self.picker = self.picker.number_of_months(count.max(1));
        self
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.picker = self.picker.accessibility_label(label);
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.picker = self.picker.accessibility_id(id);
        self
    }
    pub fn presets(mut self, presets: impl IntoIterator<Item = DateRangePreset>) -> Self {
        self.picker = self.picker.presets(presets.into_iter().collect());
        self
    }

    pub fn clearable(mut self, enabled: bool) -> Self {
        self.picker = self.picker.cleanable(enabled);
        self
    }
    /// Subscribe to user edits. Re-rendering replaces the callback without
    /// creating additional listeners on the state entity.
    pub fn on_change(
        mut self,
        f: impl Fn(&DatePickerEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for DatePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(change) = self.change.filter(|_| !self.disabled) {
            watch_event(
                &self.state,
                "date-change",
                move |event: &DatePickerEvent, w, cx| change(event, w, cx),
                w,
                cx,
            );
        }
        let p = Palette::current(cx);
        let h = height(self.size);
        let focused = !self.disabled && self.picker.focus_handle(cx).is_focused(w);
        // A pixel size also scales the kit's calendar text. Keep the trigger's
        // typography independent of the height of its enclosing control.
        let inner = if h <= px(20.) {
            ControlSize::XSmall
        } else if h < px(32.) {
            ControlSize::Small
        } else {
            ControlSize::Medium
        };
        div()
            .id((ElementId::View(self.state.entity_id()), "date-trigger"))
            .relative()
            .w_full()
            .h(h)
            .debug_selector(|| "date-trigger".into())
            .when_some(self.label, |d, label| d.aria_label(label))
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(
                field::frame_surface(p, focused, self.appearance, true)
                    .size_full()
                    .flex()
                    .items_center()
                    .text_color(p.ink)
                    .child(
                        self.picker
                            .appearance(false)
                            .disabled(self.disabled)
                            .with_size(inner)
                            .text_size(design::typography::body()),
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

/// A swatch and the current hexadecimal reading share the palette trigger.
#[derive(IntoElement)]
pub struct ColorPicker {
    glyph: Option<SharedString>,
    state: Entity<ColorPickerState>,
    change: Option<Callback<ColorPickerEvent>>,
    featured: Option<Vec<Hsla>>,
    label: SharedString,
    placeholder: Option<SharedString>,
    accessibility_id: Option<SharedString>,
    anchor: Anchor,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl ColorPicker {
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self {
        self.label(label)
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = Some(name.into());
        self
    }

    pub fn new(state: &Entity<ColorPickerState>) -> Self {
        Self {
            state: state.clone(),
            change: None,
            featured: None,
            glyph: None,
            label: labels().choose_color.into(),
            placeholder: None,
            accessibility_id: None,
            anchor: Anchor::TopLeft,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn featured_colors(mut self, colors: Vec<Hsla>) -> Self {
        self.featured = Some(colors);
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = Some(text.into());
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.accessibility_id = Some(id.into());
        self
    }
    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }
    /// Subscribe to user edits. Re-rendering replaces the callback without
    /// creating additional listeners on the state entity.
    pub fn on_change(
        mut self,
        f: impl Fn(&ColorPickerEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for ColorPicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if let Some(change) = self.change.filter(|_| !self.disabled) {
            watch_event(
                &self.state,
                "color-change",
                move |event: &ColorPickerEvent, w, cx| change(event, w, cx),
                w,
                cx,
            );
        }
        let p = Palette::current(cx);
        let h = height(self.size);
        let state = self.state.read(cx);
        let color = state.value();
        let open = state.is_open() && !self.disabled;
        let focus = state.focus_handle(cx);
        let title = color.map_or_else(
            || self.placeholder.unwrap_or_else(|| self.label.clone()),
            |c| c.to_hex().into(),
        );
        let swatch = h - px(6.);
        let trigger = div()
            .id((ElementId::View(self.state.entity_id()), "color-trigger"))
            .debug_selector(|| "color-trigger".into())
            .rounded(design::radius::control())
            .when(!self.disabled, |d| {
                d.hover(move |s| s.bg(p.hover))
                    .active(move |s| s.bg(p.press))
            })
            .flex()
            .items_center()
            .h(h)
            .gap(design::space::RELATED)
            .text_size(design::typography::body())
            .text_color(p.ink)
            .child(
                div()
                    .id("swatch")
                    .size(swatch)
                    .flex_shrink_0()
                    .when(!self.disabled && !open && color.is_some(), |d| {
                        let text = title.clone();
                        d.tooltip(move |w, cx| widgets::tooltip(text.clone(), w, cx))
                    })
                    .rounded(design::radius::control())
                    .border(if open { px(2.) } else { px(1.) })
                    .border_color(color.map_or(p.stroke, |c| c.darken(0.3)))
                    .bg(color.unwrap_or(p.control_face)),
            )
            .child(title)
            .when_some(self.glyph, |d, name| {
                d.child(crate::icon(&name, p.muted).size(design::glyph::SMALL))
            });
        if self.disabled {
            return trigger
                .opacity(design::opacity::DISABLED)
                .into_any_element();
        }
        let id = ElementId::View(self.state.entity_id());
        let state = self.state.clone();
        let set_open = move |open: bool, w: &mut Window, cx: &mut App| {
            state.update(cx, |s, cx| {
                if !open {
                    s.clear_preview(w, cx);
                }
                s.set_open(open, cx);
            });
        };
        base::ColorPicker::new((id.clone(), "color-picker"))
            .open(open)
            .track_focus(&focus)
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .accessibility_label(self.label)
            .when_some(self.accessibility_id, |d, id| d.accessibility_id(id))
            .on_open_change(set_open.clone())
            .child(
                base::Popover::new((id.clone(), "color-popup"))
                    .anchor(self.anchor)
                    .offset(design::space::COMPACT)
                    .open(open)
                    .on_open_change(move |open, w, cx| set_open(*open, w, cx))
                    .trigger_with(move |_, _, _| trigger.into_any_element())
                    .content(move |_, w, cx| {
                        let panel = palette::panel(&self.state, self.featured, w, cx);
                        let frame = fluent_popover::surface(px(288.), p, w).child(panel);
                        reveal((id, "color-panel").into(), frame, w, cx)
                    }),
            )
            .into_any_element()
    }
}
