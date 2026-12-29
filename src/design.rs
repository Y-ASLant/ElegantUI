//! Shared Fluent geometry and state transitions. Measurements are logical
//! pixels, so display scaling stays independent of the user's text zoom.
//! Color roles come from [`crate::Palette`], including for custom views.

use gpui_kit::component::Size;
use gpui_kit::{Pixels, px};

/// Height of a standard interactive row. A custom hit target never shrinks
/// below the minimum control height. Indicators may choose their own size.
pub fn control_height(size: Size) -> Pixels {
    let target = nominal_height(size);
    if matches!(size, Size::Size(_)) {
        return target;
    }
    // Only add line growth once. The physical display scale is applied later.
    let line = typography::body()
        * (f32::from(crate::theme::ThemeStyle::current().tokens.line_height) / 100.);
    let growth = (line - px(crate::theme::base_font_size() * 1.4)).max(px(0.));
    target + growth.ceil()
}

// Text already follows the user's font size. Use the unzoomed tier when
// deriving a type size, otherwise labels grow twice as the user zooms in.
fn nominal_height(size: Size) -> Pixels {
    let base = match size {
        Size::XSmall => 20.,
        Size::Small => 24.,
        Size::Medium => 32.,
        Size::Large => 40.,
        Size::Size(value) if f32::from(value).is_finite() => return value.max(px(18.)),
        Size::Size(_) => 32.,
    };
    let style = crate::theme::ThemeStyle::current();
    px((base + style.density.adjustment()).max(18.))
}

/// Scale glyphs and horizontal insets with enlarged text. Window chrome,
/// hairlines and explicitly supplied sizes are independent of this scale.
pub(crate) fn enlarged(value: Pixels) -> Pixels {
    crate::theme::font(f32::from(value)).max(value).round()
}

/// Window chrome is independent of general-purpose toolbars. Caption hit
/// targets span the row, while the centered controls leave space for dragging.
pub mod title_bar {
    use super::*;

    pub const HEIGHT: Pixels = px(36.);
    pub const COMPACT_HEIGHT: Pixels = px(32.);
    pub const MAX_HEIGHT: Pixels = px(56.);
    pub const CARD_INSET: Pixels = px(8.);
    pub const BUTTON_WIDTH: Pixels = px(46.);
    pub const CONTROL_HEIGHT: Pixels = px(28.);
}

/// Preferred content widths and preview heights at the default body size.
pub mod layout {
    use super::*;
    pub const PROPERTY_EDITOR: Pixels = px(168.);
    pub(crate) const SETTING_TEXT_HEIGHT: f32 = 42.;
    pub(crate) const TRANSFER_PANE_HEIGHT: f32 = 118.;
    /// Wrapping threshold, independent of the text line height and display scale.
    pub(crate) const SETTING_TEXT_WIDTH: Pixels = px(120.);
    /// A 128 px sample with an 8 px vertical gutter on each side.
    pub const PREVIEW: f32 = 144.;
    pub const DETAIL_PREVIEW: f32 = 254.;
    pub const CARD_FOOTER: f32 = 50.;

    /// Resolve the same zoomed extent for layout and virtual row measurement.
    pub fn extent(base: f32) -> Pixels {
        enlarged(px(base))
    }
}

/// Geometry shared by the Gallery rail and collapsible sidebars.
pub mod navigation {
    use super::*;
    pub const ROW: Pixels = px(36.);
    pub const INSET: Pixels = px(12.);
    pub const GAP: Pixels = px(4.);
    pub const MARK_WIDTH: Pixels = px(3.);
    pub const MARK_HEIGHT: Pixels = px(16.);

    pub(crate) fn tree_indent(depth: usize) -> Pixels {
        super::space::scaled(super::space::ICON_TEXT)
            + super::space::scaled(super::space::SECTION) * depth as f32
    }
}

/// Corner radii, from inset indicators to raised panels.
pub fn border_width() -> Pixels {
    px(f32::from(crate::theme::ThemeStyle::current().tokens.border))
}

pub mod radius {
    use super::*;
    pub const HAIRLINE: Pixels = px(1.);
    pub const INDICATOR: Pixels = px(2.);
    pub const INSET: Pixels = px(3.);
    pub const CONTROL: Pixels = px(4.);
    pub const SELECTION: Pixels = px(5.);
    pub const GROUP: Pixels = px(6.);
    pub const INNER_SURFACE: Pixels = px(7.);
    pub const LARGE: Pixels = px(10.);
    pub const SURFACE: Pixels = px(8.);

    pub fn selection() -> Pixels {
        resolve(SELECTION)
    }
    pub fn group() -> Pixels {
        resolve(GROUP)
    }
    pub fn inset() -> Pixels {
        resolve(INSET)
    }
    pub fn inner_surface() -> Pixels {
        resolve(INNER_SURFACE)
    }
    pub fn surface() -> Pixels {
        resolve(SURFACE)
    }
    pub fn control() -> Pixels {
        resolve(CONTROL)
    }
    /// Apply the configured control radius to the corresponding Fluent role.
    /// Round shapes such as switches and avatars use their own geometry.
    pub fn resolve(role: Pixels) -> Pixels {
        let radius = crate::theme::ThemeStyle::current().radius;
        if radius == 0 {
            return px(0.);
        }
        px((f32::from(role) + f32::from(radius) - f32::from(CONTROL)).max(0.))
    }

    /// Keep an inset face concentric with its parent, including square themes.
    pub fn nested(outer: Pixels, inset: Pixels) -> Pixels {
        (outer - inset).max(px(0.))
    }
}

/// Gaps and horizontal insets. Use a role instead of an arbitrary multiplier.
pub mod space {
    use super::*;
    pub const HAIRLINE: Pixels = px(1.);
    /// Paint-only separation between adjacent list and table highlights.
    pub const ROW_GAP: Pixels = HAIRLINE;
    pub const TIGHT: Pixels = px(2.);
    pub const COMPACT: Pixels = px(4.);
    pub const ICON_TEXT: Pixels = px(6.);
    pub const RELATED: Pixels = px(8.);
    pub const FIELD: Pixels = px(10.);
    pub const CONTROL: Pixels = px(12.);
    pub const SECTION: Pixels = px(16.);
    pub const PANEL: Pixels = px(24.);

    pub fn scaled(gap: Pixels) -> Pixels {
        (enlarged(gap) * (f32::from(crate::theme::ThemeStyle::current().tokens.spacing) / 100.))
            .round()
    }
    /// Keep outer alignment on the spacing grid for a bordered face.
    pub fn inside(gap: Pixels) -> Pixels {
        (scaled(gap) - border_width()).max(px(0.))
    }
}

/// Optical sizes used for decoration. Hit targets use [`crate::design::control_height`].
pub mod glyph {
    use super::*;
    pub const SMALL: Pixels = px(12.);
    pub const INLINE: Pixels = px(14.);
    pub const DEFAULT: Pixels = px(16.);
    pub const SETTING: Pixels = px(20.);

    /// Size the glyph against the actual hit target, including density overrides.
    pub fn button(height: Pixels) -> Pixels {
        let base = if height <= px(20.) {
            SMALL
        } else if height <= px(28.) {
            INLINE
        } else {
            DEFAULT
        };
        enlarged(base).min(height - space::COMPACT)
    }
}

/// Type sizes respect [`crate::theme::set_font_size`].
pub mod typography {
    use super::*;
    use crate::theme;
    pub(crate) fn control_label(size: Size) -> Pixels {
        body() + (nominal_height(size) - px(32.)) * 0.125
    }

    pub(crate) fn compact_label(size: Size, base: Pixels) -> Pixels {
        (base * (f32::from(nominal_height(size)) / 32.).min(1.4)).max(detail())
    }

    pub fn detail() -> Pixels {
        theme::font(11.)
    }
    pub fn caption() -> Pixels {
        theme::font(12.)
    }
    pub fn body() -> Pixels {
        theme::font(theme::base_font_size())
    }
    pub fn label() -> Pixels {
        theme::font(14.)
    }
    pub fn subtitle() -> Pixels {
        theme::font(15.)
    }
    pub fn subheading() -> Pixels {
        theme::font(16.)
    }
    pub fn window_title() -> Pixels {
        theme::font(17.)
    }
    pub fn heading() -> Pixels {
        theme::font(18.)
    }
    pub fn display() -> Pixels {
        theme::font(30.)
    }
    pub fn title() -> Pixels {
        theme::font(20.)
    }
}

pub mod opacity {
    pub(crate) const ACRYLIC_TINT: f32 = 0.85;
    pub const DISABLED: f32 = 0.5;
    pub const LINK_UNDERLINE: f32 = 0.5;
    pub(crate) const HIGH_CONTRAST_OUTLINE: f32 = 0.58;
    pub const SELECTED: f32 = 0.15;
    pub const SELECTED_HOVER: f32 = 0.20;
    pub const SELECTED_PRESS: f32 = 0.25;
    pub const HOVER: f32 = 0.055;
    pub const PRESS: f32 = 0.09;
    pub const TRACK: f32 = 0.22;
}

/// Standard durations. Interaction delays, such as the submenu dwell time,
/// are independent of whether decorative motion is reduced.
pub mod timing {
    use gpui_kit::{App, base::motion::Transition};
    use std::time::Duration;

    pub const FAST: Duration = Duration::from_millis(83);
    pub const CONTROL: Duration = Duration::from_millis(167);
    pub const NAVIGATION: Duration = Duration::from_millis(250);
    pub const EXPAND: Duration = Duration::from_millis(300);
    pub const COLLAPSE: Duration = Duration::from_millis(200);
    pub const STAGGER: Duration = Duration::from_millis(24);
    pub const MAX_STAGGER: Duration = Duration::from_millis(120);
    pub const REORDER: Duration = Duration::from_millis(220);
    pub const SPIN: Duration = Duration::from_millis(800);
    pub const SUBMENU_DELAY: Duration = Duration::from_millis(250);

    pub fn transition(duration: Duration, cx: &App) -> Transition {
        let duration = if cx.reduce_motion() {
            Duration::ZERO
        } else {
            crate::motion::duration(duration)
        };
        Transition::new(duration).ease(crate::theme::ease_move)
    }
    pub fn control(cx: &App) -> Transition {
        transition(CONTROL, cx)
    }
}

/// Elevation and focus treatments shared by all controls.
pub mod elevation {
    use crate::Palette;
    use gpui_kit::{BoxShadow, Point, hsla, point, px};
    fn alpha(a: f32) -> f32 {
        (a * f32::from(crate::theme::ThemeStyle::current().tokens.elevation) / 100.).min(1.)
    }
    pub fn hovered(dark: bool, amount: f32) -> Vec<BoxShadow> {
        let level = amount.clamp(0., 1.);
        vec![BoxShadow {
            color: hsla(0., 0., 0., alpha(level * if dark { 0.25 } else { 0.11 })),
            offset: point(px(0.), px(2.) * level),
            blur_radius: px(5.),
            spread_radius: px(0.),
            inset: false,
        }]
    }
    /// Shadow for a larger interactive surface such as a gallery tile.
    pub fn card(dark: bool, amount: f32) -> Vec<BoxShadow> {
        let level = amount.clamp(0., 1.);
        vec![BoxShadow {
            color: hsla(0., 0., 0., alpha(level * if dark { 0.24 } else { 0.09 })),
            offset: point(px(0.), px(3.) * level),
            blur_radius: px(12.),
            spread_radius: px(0.),
            inset: false,
        }]
    }
    pub fn selected() -> Vec<BoxShadow> {
        vec![BoxShadow {
            color: hsla(0., 0., 0., alpha(0.08)),
            offset: point(px(0.), px(1.)),
            blur_radius: px(2.),
            spread_radius: px(0.),
            inset: false,
        }]
    }
    /// A keyboard-only focus outline without changing layout or pointer states.
    pub fn keyboard_outline(p: Palette) -> Vec<BoxShadow> {
        let ring = |radius, color| BoxShadow {
            color,
            offset: Point::default(),
            blur_radius: px(0.),
            spread_radius: px(radius),
            inset: false,
        };
        vec![ring(3., p.ink), ring(1., p.background)]
    }

    /// Drop shadow for modal dialogs; menus, drop-down lists, and toasts omit
    /// shadows (see the window guidelines in `DESIGN.md`).
    pub fn flyout_shadow(dark: bool) -> Vec<BoxShadow> {
        vec![
            BoxShadow {
                color: hsla(0., 0., 0., alpha(if dark { 0.42 } else { 0.14 })),
                offset: point(px(0.), px(if dark { 12. } else { 8. })),
                blur_radius: px(if dark { 32. } else { 28. }),
                spread_radius: px(0.),
                inset: false,
            },
            BoxShadow {
                color: hsla(0., 0., 0., alpha(if dark { 0.25 } else { 0.06 })),
                offset: point(px(0.), px(2.)),
                blur_radius: px(if dark { 8. } else { 6. }),
                spread_radius: px(0.),
                inset: false,
            },
        ]
    }
}
