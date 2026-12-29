//! Validated, host-independent Fluent theme overrides. No file I/O.
use gpui_kit::{App, Hsla, Window, component::ThemeMode, rgb};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Density {
    Compact,
    #[default]
    Standard,
    Comfortable,
}
impl Density {
    pub(crate) fn adjustment(self) -> f32 {
        match self {
            Self::Compact => -4.,
            Self::Standard => 0.,
            Self::Comfortable => 4.,
        }
    }
}

/// An opaque sRGB color, encoded as #RRGGBB in theme files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeColor(u32);
impl ThemeColor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self(u32::from_be_bytes([0, r, g, b]))
    }
    pub fn color(self) -> Hsla {
        rgb(self.0).into()
    }
}
impl Serialize for ThemeColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&format!("#{:06X}", self.0))
    }
}
impl<'de> Deserialize<'de> for ThemeColor {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        value
            .strip_prefix('#')
            .filter(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|hex| u32::from_str_radix(hex, 16).ok())
            .map(Self)
            .ok_or_else(|| D::Error::custom("expected #RRGGBB"))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ColorOverrides {
    pub accent: Option<ThemeColor>,
    pub background: Option<ThemeColor>,
    pub foreground: Option<ThemeColor>,
    pub success: Option<ThemeColor>,
    pub warning: Option<ThemeColor>,
    pub danger: Option<ThemeColor>,
}

/// System material is opt-in per window. Unsupported environments stay opaque.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Material {
    #[default]
    Solid,
    Mica,
    /// Windows 11 alternate Mica backdrop for tabbed or layered workspaces.
    MicaAlt,
    Acrylic,
}

/// Percent units preserve layout across DPI changes. Values are bounded on
/// application so a malformed local preference cannot collapse a control.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct FluentTokens {
    pub spacing: u8,
    pub elevation: u8,
    pub surface_opacity: u8,
    pub border: u8,
    pub line_height: u8,
    pub weight: u16,
    pub material: Material,
}
impl Default for FluentTokens {
    fn default() -> Self {
        Self {
            spacing: 100,
            elevation: 100,
            surface_opacity: 100,
            border: 1,
            line_height: 140,
            weight: 400,
            material: Material::default(),
        }
    }
}
impl FluentTokens {
    pub fn bounded(self) -> Self {
        Self {
            spacing: self.spacing.clamp(75, 150),
            elevation: self.elevation.min(200),
            surface_opacity: self.surface_opacity.clamp(30, 180),
            border: self.border.min(3),
            line_height: self.line_height.clamp(120, 180),
            weight: self.weight.clamp(300, 700),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
#[non_exhaustive]
pub struct ThemeStyle {
    pub tokens: FluentTokens,
    pub light: ColorOverrides,
    pub dark: ColorOverrides,
    pub density: Density,
    #[serde(deserialize_with = "radius")]
    pub radius: u8,
    pub high_contrast: bool,
    pub speed: crate::motion::Speed,
}

fn radius<'de, D: Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    match u8::deserialize(d)? {
        v @ 0..=14 => Ok(v),
        _ => Err(D::Error::custom("radius must be between 0 and 14")),
    }
}
impl Default for ThemeStyle {
    fn default() -> Self {
        Self {
            tokens: Default::default(),
            light: Default::default(),
            dark: Default::default(),
            density: Density::Standard,
            radius: 4,
            high_contrast: false,
            speed: Default::default(),
        }
    }
}
thread_local! {
    static STYLE: Cell<ThemeStyle> = Cell::default();
    static EPOCH: Cell<u64> = const { Cell::new(0) };
}
impl ThemeStyle {
    pub fn current() -> Self {
        STYLE.get()
    }
    /// Configure both schemes without replacing unrelated overrides.
    pub fn with_accent(mut self, light: ThemeColor, dark: ThemeColor) -> Self {
        self.light.accent = Some(light);
        self.dark.accent = Some(dark);
        self
    }

    pub fn with_density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    pub fn with_radius(mut self, radius: u8) -> Self {
        self.radius = radius.min(14);
        self
    }

    /// A local color preview for explicitly styled children. Does not publish
    /// a new global theme, resize controls, or affect neighboring windows.
    pub fn preview_palette(self, cx: &App) -> crate::Palette {
        let mut p = crate::Palette::current(cx);
        if Self::current().high_contrast {
            // A custom preview must never suppress the active accessibility theme.
            return p;
        }
        for (role, color) in [
            ("accent", &mut p.accent),
            ("window-bg", &mut p.background),
            ("ink", &mut p.ink),
            ("ink-2", &mut p.muted),
            ("ink-3", &mut p.faint),
            ("stroke", &mut p.stroke),
            ("stroke-strong", &mut p.stroke_strong),
            ("glyph-stroke", &mut p.glyph),
            ("layer", &mut p.layer),
            ("layer-strong", &mut p.layer_strong),
            ("tip", &mut p.tip),
            ("flyout", &mut p.flyout),
            ("control", &mut p.control),
            ("control", &mut p.control_face),
            ("control-hover", &mut p.control_hover),
            ("control-checked", &mut p.control_checked),
            ("success", &mut p.success),
            ("warning", &mut p.warning),
            ("danger", &mut p.danger),
        ] {
            if let Some(value) = self.override_color(role, p.dark) {
                *color = value;
            }
        }
        p.ink = crate::theme::legible_ink(p.background, p.ink);
        p.muted = crate::theme::legible_ink(p.background, p.muted);
        p.faint = crate::theme::legible_ink(p.background, p.faint);
        p.on_accent = crate::theme::accent_ink(p.accent, p.dark);
        p.on_danger = crate::theme::legible_ink(p.danger, p.on_danger);
        p.chart_surface = p.background.blend(p.layer);
        p.face = p.chart_surface.blend(p.control_face);
        p.raised = p.chart_surface.blend(p.layer_strong);
        p
    }

    /// High contrast and explicit background colors need an opaque surface.
    pub fn requires_solid_background(self) -> bool {
        self.high_contrast || self.light.background.is_some() || self.dark.background.is_some()
    }

    /// The requested material after applying theme accessibility constraints.
    pub fn effective_material(self) -> Material {
        if self.requires_solid_background() {
            Material::Solid
        } else {
            self.tokens.material
        }
    }

    /// Update only the background material for windows opted into system
    /// backdrops. Palette, typography and component geometry are unchanged.
    pub fn set_material(material: Material, cx: &mut App) {
        let mut style = Self::current();
        if style.tokens.material != material {
            style.tokens.material = material;
            STYLE.set(style);
            cx.refresh_windows();
        }
    }

    pub(crate) fn epoch() -> u64 {
        EPOCH.get()
    }
    /// Set geometry, palette and motion on the UI thread, then refresh all views.
    pub fn apply(mut self, mode: ThemeMode, w: &mut Window, cx: &mut App) {
        self.radius = self.radius.min(14);
        self.tokens = self.tokens.bounded();
        if STYLE.replace(self) != self {
            EPOCH.set(EPOCH.get().wrapping_add(1));
        }
        crate::apply(mode, w, cx);
        cx.refresh_windows();
    }
    pub fn colors(self, dark: bool) -> ColorOverrides {
        if dark { self.dark } else { self.light }
    }

    pub(crate) fn override_color(self, role: &str, dark: bool) -> Option<Hsla> {
        if self.high_contrast {
            let (ink, base) = if dark {
                (0xffffff, 0x000000)
            } else {
                (0x000000, 0xffffff)
            };
            let tone = match role {
                "window-bg" | "flyout" | "layer" | "layer-strong" | "control" | "tip"
                | "control-hover" | "control-checked" => base,
                "ink" | "ink-2" | "ink-3" | "stroke-strong" | "glyph-stroke" => ink,
                "stroke" => {
                    if dark {
                        0xbababa
                    } else {
                        0x494949
                    }
                }
                "accent" => {
                    if dark {
                        0xffe55a
                    } else {
                        0x003c99
                    }
                }
                _ => return None,
            };
            return Some(rgb(tone).into());
        }
        let palette = self.colors(dark);
        match role {
            "window-bg" => palette.background,
            "ink" => palette.foreground,
            "accent" => palette.accent,
            "success" => palette.success,
            "warning" => palette.warning,
            "danger" => palette.danger,
            _ => None,
        }
        .map(ThemeColor::color)
    }
}

#[cfg(test)]
mod tests {
    use super::{ThemeColor, ThemeStyle};
    #[test]
    fn profile_round_trip_and_reject_invalid_tokens() {
        let mut theme = ThemeStyle::default();
        theme.light.accent = Some(ThemeColor::rgb(0, 42, 255));
        let json = serde_json::to_string(&theme).unwrap();
        assert!(json.contains("#002AFF"));
        assert_eq!(theme, serde_json::from_str(&json).unwrap());
        for value in [
            r#"{"radius":15}"#,
            r##"{"dark":{"foreground":"#bad"}} "##,
            r#"{"speed":"unknown"}"#,
            r#"{"accent":"invalid"}"#,
        ] {
            assert!(
                serde_json::from_str::<ThemeStyle>(value).is_err(),
                "{value}"
            );
        }
    }
}
