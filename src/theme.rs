//! Semantic application roles backed by the active GPUI theme.
mod card_content;
pub use card_content::card_content;

#[cfg(windows)]
mod transparency;

use gpui_kit::component::{ActiveTheme, Icon, Theme, ThemeMode};
use gpui_kit::*;

use super::units::ByteUnit;
use crate::fonts::FontRole;
pub use crate::theme_profile::{
    ColorOverrides, Density, FluentTokens, Material, ThemeColor, ThemeStyle,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Emphasis for names, headings and navigation. Segoe UI Variable supplies
/// this weight. Requesting 600 selects YaHei UI Bold for Chinese text.
pub const LABEL_WEIGHT: FontWeight = FontWeight::MEDIUM;

/// How much of the accent tints a selected row of a list on a page or in a
/// dialog (`widgets::selection_mark`); the component tables' `table_active`
/// too.
pub use crate::design::opacity::SELECTED as SELECTED_TINT;

#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Default))]
#[non_exhaustive]
pub struct Palette {
    pub ink: Hsla,
    pub muted: Hsla,
    pub faint: Hsla,
    pub background: Hsla,
    pub layer: Hsla,
    pub chart_surface: Hsla,
    pub layer_strong: Hsla,
    pub stroke: Hsla,
    pub stroke_strong: Hsla,
    pub tip: Hsla,
    pub control: Hsla,
    pub hover: Hsla,
    pub accent: Hsla,
    pub cpu: Hsla,
    pub cpu_e: Hsla,
    /// LP E-cores: apart from both other core colours under red-green
    /// colour vision deficiencies too, where a violet would match `cpu_e`.
    pub cpu_lp: Hsla,
    pub memory: Hsla,
    pub io: Hsla,
    pub network: Hsla,
    pub gpu: Hsla,
    pub npu: Hsla,
    pub battery: Hsla,
    /// Temperatures on the history page.
    pub temperature: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub danger: Hsla,
    /// The process list's categories (`processes.section.*`): apps,
    /// background processes and Windows processes. Apart from the heat of
    /// busy cells and the green of new processes.
    pub group_apps: Hsla,
    pub group_background: Hsla,
    pub group_windows: Hsla,
    /// Users' groups, in turn; the system's group takes `group_windows`.
    pub group_users: [Hsla; 3],
    pub heat: Hsla,
    /// Icons standing in for a missing process icon.
    pub glyph: Hsla,
    pub hover_strong: Hsla,
    /// Fluent roles used by controls, dialogs and notices.
    pub flyout: Hsla,
    /// The Fluent control face (`control` token), unmixed by the component theme.
    pub face: Hsla,
    /// The raised layer over a card, opaque: what passes under it stays hidden.
    pub raised: Hsla,
    /// Fluent control translucent faces (`control`, `control-hover`,
    /// `control-checked` tokens) over whatever is behind, a 1 px stroke, and a
    /// stronger bottom edge (`control_edge`).
    pub control_face: Hsla,
    pub control_hover: Hsla,
    pub control_checked: Hsla,
    /// Laid over the 1 px stroke along a control's bottom so the combined
    /// alpha matches `stroke_strong` (GPUI borders have one colour).
    pub control_edge: Hsla,
    pub press: Hsla,
    pub on_accent: Hsla,
    pub on_danger: Hsla,
    pub dark: bool,
}
/// `name` over `layer` over `window-bg`, as one opaque colour.
fn on_card(name: &str, dark: bool) -> Hsla {
    let color = token("window-bg", dark)
        .blend(token("layer", dark))
        .blend(token(name, dark));
    Hsla { a: 1., ..color }
}
/// What, laid over `under`, gives `over` in its place: both are the same
/// colour at different strengths (the strokes are white or black).
fn remainder(under: Hsla, over: Hsla) -> Hsla {
    if under.a >= 1. {
        return over;
    }
    Hsla {
        a: 1. - (1. - over.a) / (1. - under.a),
        ..over
    }
}
/// A colour token of the active mode, falling back to the light value.
pub fn token(name: &str, dark: bool) -> Hsla {
    if let Some(color) = ThemeStyle::current().override_color(name, dark) {
        return color;
    }
    let design = design();
    let mut color = parse_color(
        design[if dark { "dark" } else { "light" }][name]
            .as_str()
            .or_else(|| design["light"][name].as_str())
            .expect("theme token"),
    );
    if matches!(name, "layer" | "layer-strong" | "control" | "control-hover") {
        color.a =
            (color.a * f32::from(ThemeStyle::current().tokens.surface_opacity) / 100.).min(1.);
    }
    color
}
/// A product token without a component-library role, for the active mode.
pub fn role(cx: &App, key: &str) -> Hsla {
    token(key, cx.theme().mode == ThemeMode::Dark)
}
/// Translucent background roles. Inputs, selected items and popups retain their
/// own fills and never inherit the tint of a containing card.
#[derive(Clone, Copy)]
pub(crate) enum MaterialLayer {
    Frame,
    Card,
    Inset,
}

impl MaterialLayer {
    fn fills(self, dark: bool, opacity: u8) -> [Hsla; 2] {
        // Only cache immutable color definitions. Windows can share a theme
        // while opting into different backdrops or changing opacity at runtime.
        type Fills = std::sync::OnceLock<[[Hsla; 2]; 2]>;
        static FRAME: Fills = Fills::new();
        static CARD: Fills = Fills::new();
        static INSET: Fills = Fills::new();
        let (cache, key) = match self {
            Self::Frame => (&FRAME, "material-frame"),
            Self::Card => (&CARD, "layer"),
            Self::Inset => (&INSET, "material-inset"),
        };
        let colors = cache.get_or_init(|| {
            let strong = format!("{key}-strong");
            ["light", "dark"].map(|mode| {
                let tokens = &design()[mode];
                [key, &strong]
                    .map(|name| parse_color(tokens[name].as_str().expect("material color")))
            })
        });
        colors[usize::from(dark)].map(|mut color| {
            color.a = (color.a * f32::from(opacity) / 100.).min(1.);
            color
        })
    }
}

/// What a cached palette depends on: the mode, the accent and the base colours.
type PaletteKey = (ThemeMode, Hsla, Hsla, Hsla, u64);
impl Palette {
    /// The palette of the active theme. Built once per theme and accent: table
    /// cells ask for it on every frame, and building it parses theme tokens.
    pub fn current(cx: &App) -> Self {
        thread_local! {
            static CACHE: std::cell::Cell<Option<(PaletteKey, Palette)>> =
                const { std::cell::Cell::new(None) };
        }
        let theme = cx.theme();
        let key = (
            theme.mode,
            theme.colors.primary,
            theme.colors.foreground,
            theme.colors.background,
            ThemeStyle::epoch(),
        );
        if let Some((cached, palette)) = CACHE.get()
            && cached == key
        {
            return palette;
        }
        let palette = Self::build(cx);
        CACHE.set(Some((key, palette)));
        palette
    }

    /// Frame, card and nested fills follow the same WinUI roles on solid and
    /// system backgrounds. Only contrast correction depends on the window.
    pub(crate) fn for_surface(window: &Window, cx: &App, layer: MaterialLayer) -> Self {
        let mut palette = Self::current(cx);
        let style = ThemeStyle::current();
        if !style.high_contrast {
            let opacity = style.tokens.surface_opacity;
            [palette.layer, palette.layer_strong] = layer.fills(palette.dark, opacity);
            if uses_acrylic(window, cx) {
                let parent = card_content::background(window.window_handle().window_id());
                palette.protect_acrylic_text(layer, parent);
            }
        }
        palette
    }

    // The desktop is composed after our swap chain. Never sample other
    // windows: bound the contrast locally using the adverse end of the
    // luminance range, keeping the space between cards completely clear.
    fn protect_acrylic_text(&mut self, layer: MaterialLayer, parent: Option<Hsla>) {
        let backdrop = if self.dark { white() } else { black() };
        let behind = match (layer, parent) {
            (MaterialLayer::Inset, Some(fill)) => backdrop.blend(fill),
            _ => backdrop,
        };
        let ink = self.ink;
        let guarded = |fill: Hsla| {
            if contrast_ratio(ink, behind.blend(fill)) >= 4.5 {
                fill
            } else if self.dark {
                // WinUI CardBackgroundFillColorOnThinAcrylicDefault.
                black().opacity(166. / 255.)
            } else {
                Hsla::from(rgb(0xf6f6f6)).opacity(230. / 255.)
            }
        };
        let weakest = |a, b| {
            if contrast_ratio(ink, a) < contrast_ratio(ink, b) {
                a
            } else {
                b
            }
        };
        self.layer = guarded(self.layer);
        let limit = if matches!(layer, MaterialLayer::Inset) {
            // Test the bare track and its header on the same local background.
            let row = behind.blend(self.layer);
            if contrast_ratio(ink, row.blend(self.layer_strong)) < 4.5 {
                self.layer_strong = guarded(self.layer_strong);
            }
            weakest(row, row.blend(self.layer_strong))
        } else {
            self.layer_strong = guarded(self.layer_strong);
            weakest(behind.blend(self.layer), behind.blend(self.layer_strong))
        };
        self.ink = legible_ink(limit, ink);
        self.muted = supporting_ink(self.muted, limit, self.ink);
        self.faint = supporting_ink(self.faint, limit, self.ink);
        // The error role is also used as a button face. Keep its hue and
        // recheck the corresponding label if we need to adjust the face.
        if contrast_ratio(self.danger, limit) < 4.5 {
            let edge = if self.dark { white() } else { black() };
            let mut t = 0.125;
            while t < 1. && contrast_ratio(mix(self.danger, edge, t), limit) < 4.5 {
                t += 0.125;
            }
            self.danger = mix(self.danger, edge, t);
            self.on_danger = legible_ink(self.danger, self.on_danger);
        }
    }

    pub(crate) fn for_inset(window: &Window, cx: &App) -> Self {
        Self::for_surface(window, cx, MaterialLayer::Inset)
    }

    fn build(cx: &App) -> Self {
        let theme = cx.theme();
        let colors = &theme.colors;
        let dark = theme.mode == ThemeMode::Dark;
        Self {
            success: token("success", dark),
            warning: token("warning", dark),
            glyph: token("glyph-stroke", dark),
            hover_strong: token("hover-strong", dark),
            stroke_strong: token("stroke-strong", dark),
            flyout: token("flyout", dark),
            // Opaque equivalents of the translucent control colours over a card:
            // stacked translucent fills darken on the transparent window surface.
            face: on_card("control", dark),
            raised: on_card("layer-strong", dark),
            control_face: token("control", dark),
            control_hover: token("control-hover", dark),
            control_checked: token("control-checked", dark),
            control_edge: remainder(token("stroke", dark), token("stroke-strong", dark)),
            press: token("press", dark),
            on_accent: colors.primary_foreground,
            on_danger: legible_ink(token("danger", dark), token("on-danger", dark)),
            dark,
            ink: colors.foreground,
            muted: colors.muted_foreground,
            faint: supporting_ink(token("ink-3", dark), colors.background, colors.foreground),
            background: colors.background,
            layer: colors.group_box,
            chart_surface: colors.background.blend(colors.group_box),
            // Raised marks and pills (the menus' surface is `popover`).
            layer_strong: token("layer-strong", dark),
            stroke: colors.border,
            tip: token("tip", dark),
            control: colors.secondary,
            hover: colors.list_hover,
            accent: colors.primary,
            cpu: colors.chart_1,
            cpu_e: token("cpu-e", dark),
            cpu_lp: token("cpu-lp", dark),
            memory: colors.chart_2,
            io: colors.chart_3,
            network: colors.chart_4,
            gpu: colors.chart_5,
            npu: token("npu", dark),
            battery: colors.chart_bullish,
            temperature: token("temp", dark),
            danger: role(cx, "danger"),
            group_apps: token("group-apps", dark),
            group_background: token("group-background", dark),
            group_windows: token("group-windows", dark),
            group_users: [
                token("group-user-1", dark),
                token("group-user-2", dark),
                token("group-user-3", dark),
            ],
            heat: parse_color(&format!(
                "rgb({})",
                design()[if theme.mode == ThemeMode::Dark {
                    "dark"
                } else {
                    "light"
                }]["heat-rgb"]
                    .as_str()
                    .expect("heat color")
            )),
        }
    }
}
// Preserve the Fluent on-accent role when it remains legible. A system
// accent can be much lighter or darker than the bundled blue.
fn luminance(color: Hsla) -> f32 {
    let c = Rgba::from(color);
    let linear = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r) + 0.7152 * linear(c.g) + 0.0722 * linear(c.b)
}

/// Relative luminance contrast of two opaque sRGB colors.
pub fn contrast_ratio(a: Hsla, b: Hsla) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub(crate) fn accent_ink(color: Hsla, dark: bool) -> Hsla {
    legible_ink(color, token("on-accent", dark))
}

// Keep the theme's preferred foreground whenever it works. Resolve once
// when constructing the palette, never while drawing individual text runs.
fn supporting_ink(preferred: Hsla, background: Hsla, ink: Hsla) -> Hsla {
    if contrast_ratio(preferred, background) >= 4.5 {
        preferred
    } else {
        legible_ink(background, ink)
    }
}

// Tinted action faces stay opaque, so the surface underneath cannot
// wash out the label during pointer feedback.
pub(crate) fn action_fills(fill: Hsla, ink: Hsla) -> (Hsla, Hsla) {
    let edge = if ink.l > 0.5 { black() } else { white() };
    // Leave visible travel even at the black/white endpoints.
    let edge = if (fill.l - edge.l).abs() < 0.1 {
        ink
    } else {
        edge
    };
    (mix(fill, edge, 0.08), mix(fill, edge, 0.16))
}

pub(crate) fn legible_ink(color: Hsla, preferred: Hsla) -> Hsla {
    let y = luminance(color);
    let fg = luminance(preferred);
    if (y.max(fg) + 0.05) / (y.min(fg) + 0.05) >= 4.5 {
        preferred
    } else if y > 0.179 {
        black()
    } else {
        white()
    }
}

#[derive(Default)]
struct ThemeGeneration(u64);
impl Global for ThemeGeneration {}

/// Animate a mode change from the displayed palette. Reapplying any theme
/// invalidates queued frames, including a rapid reversal during the fade.
pub fn transition_from(before: Palette, window: &mut Window, cx: &mut App) {
    let after = Palette::current(cx);
    if before.dark == after.dark || cx.reduce_motion() || ThemeStyle::current().high_contrast {
        return;
    }
    let generation = cx.global::<ThemeGeneration>().0;
    let start = cx.background_executor().now();
    let duration = crate::motion::duration(crate::design::timing::NAVIGATION);
    fn tick(
        before: Palette,
        after: Palette,
        generation: u64,
        start: Instant,
        duration: Duration,
        window: &mut Window,
        cx: &mut App,
    ) {
        if cx.global::<ThemeGeneration>().0 != generation {
            return;
        }
        let elapsed = cx
            .background_executor()
            .now()
            .saturating_duration_since(start);
        let done = cx.reduce_motion() || elapsed >= duration;
        let t = if done {
            1.
        } else {
            ease_move(elapsed.as_secs_f32() / duration.as_secs_f32())
        };
        let background = mix(before.background, after.background, t);
        let ink = if contrast_ratio(before.ink, background) > contrast_ratio(after.ink, background)
        {
            before.ink
        } else {
            after.ink
        };
        let theme = Theme::global_mut(cx);
        theme.colors.background = background;
        theme.colors.foreground = if done { after.ink } else { ink };
        theme.colors.group_box = mix(before.layer, after.layer, t);
        theme.colors.muted_foreground = if done { after.muted } else { ink.opacity(0.82) };
        theme.colors.primary = mix(before.accent, after.accent, t);
        theme.colors.primary_foreground = accent_ink(theme.colors.primary, after.dark);
        theme.tokens = theme.colors.into();
        Theme::sync_base(cx);
        cx.refresh_windows();
        if !done {
            crate::motion::next_frame(window, cx, move |w, cx| {
                tick(before, after, generation, start, duration, w, cx)
            });
        }
    }
    tick(before, after, generation, start, duration, window, cx);
}

/// Apply the system appearance now and on future appearance changes.
/// Register on the main window once. Drop the subscription before switching
/// to a fixed mode, or detach it to follow the system for the window lifetime.
pub fn follow_system(window: &mut Window, cx: &mut App) -> Subscription {
    fn sync(window: &mut Window, cx: &mut App) {
        crate::apply(window.appearance().into(), window, cx);
        cx.refresh_windows();
    }
    sync(window, cx);
    window.observe_window_appearance(sync)
}

pub fn apply(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    let generation = cx
        .try_global::<ThemeGeneration>()
        .map_or(0, |v| v.0.wrapping_add(1));
    cx.set_global(ThemeGeneration(generation));
    Theme::change(mode, Some(window), cx);
    let color = |key: &str| token(key, mode == ThemeMode::Dark);
    resolve_families(cx);
    let sans = family(Kind::Sans);
    let accent = crate::accent::current(mode, cx);
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.background = color("window-bg");
    tokens.colors.foreground = color("ink");
    // Opaque: menus paint their shadow under the whole surface, where it would
    // darken a translucent one.
    tokens.colors.surface = Hsla {
        a: 1.,
        ..color("flyout")
    };
    tokens.colors.surface_foreground = color("ink");
    tokens.colors.primary = accent;
    tokens.colors.primary_foreground = accent_ink(accent, mode == ThemeMode::Dark);
    tokens.colors.secondary = color("control");
    tokens.colors.secondary_foreground = color("ink");
    tokens.colors.muted = color("layer");
    let secondary_ink = supporting_ink(color("ink-2"), color("window-bg"), color("ink"));
    tokens.colors.muted_foreground = secondary_ink;
    tokens.colors.accent = color("hover");
    tokens.colors.accent_foreground = color("ink");
    tokens.colors.destructive = color("danger");
    tokens.colors.destructive_foreground = legible_ink(color("danger"), color("on-danger"));
    tokens.colors.border = color("stroke");
    // Kit uses input for cell and outline borders. In high contrast
    // the control fill intentionally matches the window background.
    tokens.colors.input = if ThemeStyle::current().high_contrast {
        // Outline buttons blend this stroke into their selected fill. Leave
        // contrast for both the border against the page and text on the fill.
        color("ink").opacity(crate::design::opacity::HIGH_CONTRAST_OUTLINE)
    } else {
        color("stroke-strong")
    };
    tokens.colors.ring = accent;
    tokens.typography.md.size = font(base_font_size());
    tokens.typography.sans = sans;
    tokens.typography.mono = mono_font();
    tokens.typography.mono_md.size = font(base_font_size());
    theme.apply_semantic_tokens(&tokens);
    theme.colors.group_box = color("layer");
    theme.colors.list_hover = color("hover");
    theme.colors.sidebar_accent = color("hover-strong");
    theme.colors.sidebar_accent_foreground = color("ink");
    theme.colors.sidebar_border = color("stroke");
    theme.colors.sidebar_foreground = secondary_ink;
    // The workspace card paints the layer; the table itself stays clear.
    theme.colors.table = color("layer").opacity(0.);
    theme.colors.table_head = color("layer").opacity(0.);
    theme.colors.table_head_foreground = secondary_ink;
    theme.colors.table_hover = color("hover");
    theme.colors.table_row_border = color("stroke").opacity(0.);
    // Selected rows: the accent at 15%, with the mark drawn by the row itself
    // (`widgets::selection_mark`).
    theme.colors.table_active = theme.colors.primary.opacity(SELECTED_TINT);
    theme.colors.table_active_border = theme.colors.primary.opacity(0.);
    theme.list.active_highlight = true;
    // Destructive text is also used on neutral surfaces (e.g. a failed file).
    theme.colors.danger_hover = theme.colors.danger;
    theme.colors.danger_active = theme.colors.danger.opacity(0.9);
    theme.colors.tab_foreground = secondary_ink;
    theme.colors.tab_active_foreground = color("ink");
    theme.colors.tab_active = color("control-checked");
    theme.colors.tab_bar = color("control");
    theme.colors.tab_bar_segmented = color("window-bg").blend(color("control"));
    theme.colors.switch = color("ink-3");
    theme.colors.switch_thumb = color("window-bg");
    theme.colors.progress_bar = accent;
    theme.colors.table_even = color("layer").opacity(0.);
    theme.colors.title_bar = color("window-bg").opacity(0.);
    theme.colors.title_bar_border = color("stroke").opacity(0.);
    theme.colors.chart_1 = color("cpu");
    theme.colors.chart_2 = color("mem");
    theme.colors.chart_3 = color("io");
    theme.colors.chart_4 = color("net");
    theme.colors.chart_5 = color("gpu");
    theme.colors.chart_bullish = color("bat");
    // The stock dialog overlay owns the dim.
    theme.colors.overlay = color("scrim");
    // Dialogs, menus and notices use an 8 px corner radius.
    theme.radius = crate::design::radius::control();
    theme.radius_lg = crate::design::radius::surface();
    theme.tokens = theme.colors.into();
    Theme::sync_base(cx);
    sync_material(window, cx);
}
pub(crate) fn install_surface(cx: &mut App) {
    gpui_kit::base::Root::register_plugin(cx, |_, _| ProductSurface);
}
struct ProductSurface;
impl Render for ProductSurface {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
impl gpui_kit::base::RootPlugin for ProductSurface {
    fn prepare(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        crate::motion::begin_frame(window, cx);
        // A theme change can originate in a different window. DWM keeps
        // its own dark-mode flag for each HWND.
        sync_material(window, cx);
        // Preserve Fluent's 16-unit layout grid at the default 13px type
        // size, scaling Kit's rem helpers in step with ElegantUI typography.
        window.set_rem_size(font(f32::from(dimension("unit"))));
    }
    fn style(&self, surface: &mut Stateful<Div>, window: &mut Window, cx: &mut App) {
        let state = backdrop(window, cx);
        #[cfg(windows)]
        {
            let effects =
                system_transparency(cx) && !ThemeStyle::current().requires_solid_background();
            crate::renderer::d3d11::set_surfaces(
                window,
                state.map(|_| cx.theme().colors.background.into()),
                effects.then(|| crate::widgets::flyout_background(Palette::current(cx).flyout)),
            );
        }
        if let Some(state) = state {
            use gpui_kit::gpui::Refineable;
            let background = cx.theme().colors.background;
            let duration =
                if !system_transparency(cx) || ThemeStyle::current().requires_solid_background() {
                    Duration::ZERO
                } else {
                    crate::design::timing::FAST
                };
            let opacity = crate::motion::transition(
                "elegant-window-tint",
                state.cover_opacity(),
                duration,
                window,
                cx,
            );
            surface
                .style()
                .refine(&StyleRefinement::default().bg(background.opacity(opacity)));
            if state.pending() && opacity >= 1. {
                // Register from the root draw, not the input callback. Only now
                // will the opaque frame be presented before the next callback.
                window.on_next_frame(move |w, cx| {
                    // Another window may have changed the shared theme since draw.
                    sync_material(w, cx);
                    if backdrop(w, cx) == Some(state) {
                        commit_backdrop(state, w, cx);
                    }
                });
            }
        }
        // Characters the interface family lacks (Chinese above all) fall back
        // through the theme's font list. Left to DirectWrite, an English system
        // locale renders Chinese in the Japanese Yu Gothic UI.
        surface.text_style().font_fallbacks = Some(font_fallbacks());
        // Keep changing readings stable across pages, dialogs and notices.
        surface.text_style().font_features = Some(tabular());
        surface.text_style().font_weight =
            Some(FontWeight(f32::from(ThemeStyle::current().tokens.weight)));
        // The page, dialogs and notices inherit the shared body line height.
        surface.text_style().line_height = Some(line_height());
    }
}
pub(crate) fn design() -> &'static serde_json::Value {
    static DESIGN: std::sync::OnceLock<serde_json::Value> = std::sync::OnceLock::new();
    DESIGN.get_or_init(|| {
        serde_json::from_str(include_str!("../resources/theme.json")).expect("product theme")
    })
}
/// Large figures and titles use the display optical size where the system
/// has it, or the interface family the user chose.
pub fn display_font() -> SharedString {
    family(Kind::Display)
}
/// Addresses, ports, commands and code use the monospaced family.
pub fn mono_font() -> SharedString {
    family(Kind::Mono)
}
/// Hover hints: the family of the system's tooltips, which the interface's
/// native `title` tooltips used (or the interface family the user chose),
/// and the families for characters it lacks.
pub fn tooltip_font() -> (SharedString, FontFallbacks) {
    (family(Kind::Tooltip), fallbacks(Kind::Tooltip))
}
/// The interface families after the one in use, for characters it lacks.
fn font_fallbacks() -> FontFallbacks {
    fallbacks(Kind::Sans)
}

/// A family's part in the interface: a list in `resources/theme.json`'s
/// `fonts`, and the role whose chosen family takes its place.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Sans,
    Display,
    Mono,
    Tooltip,
}

impl Kind {
    const ALL: [Kind; 4] = [Kind::Sans, Kind::Display, Kind::Mono, Kind::Tooltip];

    fn key(self) -> &'static str {
        match self {
            Kind::Sans => "sans",
            Kind::Display => "display",
            Kind::Mono => "mono",
            Kind::Tooltip => "tooltip",
        }
    }

    fn role(self) -> FontRole {
        match self {
            Kind::Mono => FontRole::Mono,
            Kind::Sans | Kind::Display | Kind::Tooltip => FontRole::Interface,
        }
    }
}

/// What became of the family the user chose for a role, as last applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Chosen {
    /// None: the theme's families.
    Default,
    /// The family chosen is in use.
    Applied(SharedString),
    /// The system has no family by the name saved (uninstalled since, or the
    /// preferences came from another computer); the theme's are in use until
    /// it is installed again.
    Missing(SharedString),
    /// A symbol or icon font, or one without Latin letters, which cannot show
    /// the interface; the theme's are in use.
    Unsuitable(SharedString),
}

/// The families in use: the theme's first installed ones, with those the
/// user chose in their place.
struct Families {
    choice: [Option<SharedString>; 2],
    chosen: [Chosen; 2],
    kinds: [SharedString; 4],
}

thread_local! {
    /// The families the user chose, by `FontRole::index`; `apply` takes them up.
    static CHOICE: RefCell<[Option<SharedString>; 2]> = RefCell::default();
    /// The theme's own families, found once: what a choice falls back to.
    static THEME_FAMILIES: RefCell<Option<[SharedString; 4]>> = const { RefCell::new(None) };
    static FAMILIES: RefCell<Option<Families>> = const { RefCell::new(None) };
    /// The fallback lists by kind and interface language.
    static FALLBACKS: RefCell<HashMap<(u8, &'static str), FontFallbacks>> = RefCell::default();
    /// Changes with the families in use (`font_epoch`).
    static FONT_EPOCH: Cell<u32> = const { Cell::new(0) };
}

/// Sets the family the user chose for `role`, or none for the theme's; the
/// caller applies the theme again (`apply`), which takes it up, and redraws.
pub fn choose_font(role: FontRole, family: Option<String>) {
    CHOICE.with(|choice| choice.borrow_mut()[role.index()] = family.map(SharedString::from));
}

/// What became of the family chosen for `role` when the theme was last applied.
pub fn chosen_font(role: FontRole) -> Chosen {
    FAMILIES.with(|families| {
        families
            .borrow()
            .as_ref()
            .map_or(Chosen::Default, |families| {
                families.chosen[role.index()].clone()
            })
    })
}

/// The theme's own family for `role`: what is in use without a choice.
pub fn theme_font(role: FontRole) -> SharedString {
    let kind = match role {
        FontRole::Interface => Kind::Sans,
        FontRole::Mono => Kind::Mono,
    };
    THEME_FAMILIES
        .with(|families| families.borrow().as_ref().map(|f| f[kind as usize].clone()))
        .unwrap_or_else(|| listed(kind))
}

/// A number that changes whenever the families in use do: measurements
/// kept across frames (column widths, toolbar levels) compare it, as they
/// compare the font size.
pub fn font_epoch() -> u32 {
    FONT_EPOCH.get()
}

/// The family in use for `kind`; before the theme is applied (in tests), the
/// first of its theme list.
fn family(kind: Kind) -> SharedString {
    FAMILIES
        .with(|families| {
            families
                .borrow()
                .as_ref()
                .map(|families| families.kinds[kind as usize].clone())
        })
        .unwrap_or_else(|| listed(kind))
}

fn listed(kind: Kind) -> SharedString {
    SharedString::new_static(theme_list(kind.key()).first().copied().unwrap_or_default())
}

/// The names of a `fonts` list of the theme.
fn theme_list(key: &str) -> Vec<&'static str> {
    design()["fonts"][key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(serde_json::Value::as_str)
        .collect()
}

/// The families of a kind's theme list after the one in use, then the
/// interface language's families for its script, for the characters it lacks.
fn fallbacks(kind: Kind) -> FontFallbacks {
    let key = (kind as u8, "zh-CN");
    if let Some(cached) = FALLBACKS.with(|cache| cache.borrow().get(&key).cloned()) {
        return cached;
    }
    let fallbacks = FontFallbacks::from_fonts(crate::fonts::fallbacks(
        &family(kind),
        &theme_list(kind.key()),
        &[
            crate::platform::script_fonts(),
            theme_list("fallback").as_slice(),
        ]
        .concat(),
    ));
    FALLBACKS.with(|cache| cache.borrow_mut().insert(key, fallbacks.clone()));
    fallbacks
}

/// Finds the families in use when the choices changed since: the first of
/// each theme list that the system has (a missing family would otherwise
/// fall back to a proportional default), or the family chosen where it is
/// installed and can show the interface.
///
/// A family found missing stays so until the app restarts: the text system
/// keeps the fallback it resolved to. One installed since, never asked for
/// before, is found (the text system reads the fonts again for it).
fn resolve_families(cx: &App) {
    let choice = CHOICE.with(|choice| choice.borrow().clone());
    if FAMILIES.with(|families| {
        families
            .borrow()
            .as_ref()
            .is_some_and(|families| families.choice == choice)
    }) {
        return;
    }
    let system = cx.text_system();
    // Resolved to itself and not to a fallback: the family is installed.
    let installed = |name: &str| {
        let id = system.resolve_font(&gpui_kit::font(name.to_string()));
        system
            .get_font_for_id(id)
            .is_some_and(|resolved| resolved.family.as_ref() == name)
    };
    let theme = THEME_FAMILIES.with(|families| {
        families
            .borrow_mut()
            .get_or_insert_with(|| {
                Kind::ALL.map(|kind| {
                    crate::platform::system_fonts(kind == Kind::Mono)
                        .iter()
                        .copied()
                        .chain(theme_list(kind.key()))
                        .find(|name| installed(name))
                        .map(SharedString::new_static)
                        .unwrap_or_else(|| {
                            if kind == Kind::Mono {
                                cx.theme().mono_font_family.clone()
                            } else {
                                cx.theme().font_family.clone()
                            }
                        })
                })
            })
            .clone()
    });
    let chosen = FontRole::ALL.map(|role| match choice[role.index()].clone() {
        None => Chosen::Default,
        Some(name) if !installed(&name) => Chosen::Missing(name),
        Some(name) if !crate::fonts::supports_role(system, &name, role) => Chosen::Unsuitable(name),
        Some(name) => Chosen::Applied(name),
    });
    let kinds = Kind::ALL.map(|kind| match &chosen[kind.role().index()] {
        Chosen::Applied(name) => name.clone(),
        _ => theme[kind as usize].clone(),
    });
    let changed = FAMILIES.with(|families| {
        let mut families = families.borrow_mut();
        let changed = families.as_ref().is_none_or(|old| old.kinds != kinds);
        *families = Some(Families {
            choice,
            chosen,
            kinds,
        });
        changed
    });
    if changed {
        FALLBACKS.with(|cache| cache.borrow_mut().clear());
        FONT_EPOCH.set(FONT_EPOCH.get().wrapping_add(1));
    }
}
pub fn dimension(key: &str) -> Pixels {
    px(design()["layout"][key].as_f64().expect("layout token") as f32)
}
thread_local! {
    /// The base font size (`fontSize`) over the theme's, see `font`.
    static FONT_SCALE: std::cell::Cell<f32> = const { std::cell::Cell::new(1.) };
}
/// The theme's base font size, which the interface's text sizes are written for.
pub fn base_font_size() -> f32 {
    static BASE: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    *BASE.get_or_init(|| design()["fontSize"].as_f64().expect("theme font size") as f32)
}
/// The inherited line height is 1.4 times the font size.
/// GPUI's default (about 1.618) made wrapped text,
/// and the boxes it sizes, taller than the interface's.
pub fn line_height() -> DefiniteLength {
    if ThemeStyle::current().tokens.line_height != 140 {
        return relative(f32::from(ThemeStyle::current().tokens.line_height) / 100.);
    }
    // Read once and share across text layouts.
    static LINE_HEIGHT: std::sync::OnceLock<f32> = std::sync::OnceLock::new();
    relative(
        *LINE_HEIGHT
            .get_or_init(|| design()["lineHeight"].as_f64().expect("theme line height") as f32),
    )
}
/// A text size written for the theme's 13 px base, following the base font
/// size the user chose. Named controls grow with text through `design`.
pub fn font(size: f32) -> Pixels {
    px(size * FONT_SCALE.get())
}
/// A text size from the layout tokens (figures, titles), as `font`.
pub fn font_dimension(key: &str) -> Pixels {
    font(f32::from(dimension(key)))
}
/// Use the same family and fallbacks as the text drawn by the product surface.
pub fn text_run(text: &str, weight: FontWeight, cx: &App) -> TextRun {
    let mut font = gpui_kit::font(cx.theme().font_family.clone());
    font.fallbacks = Some(font_fallbacks());
    font.features = tabular();
    font.weight = weight;
    TextRun {
        len: text.len(),
        font,
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}
/// Equal-width digits shared by rendered text and its width measurements.
pub fn tabular() -> FontFeatures {
    static FEATURES: std::sync::OnceLock<FontFeatures> = std::sync::OnceLock::new();
    FEATURES
        .get_or_init(|| FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)])))
        .clone()
}
/// The width of one line of interface text at `size`.
pub fn text_width(text: &str, size: Pixels, window: &Window, cx: &App) -> Pixels {
    window
        .text_system()
        .layout_line(text, size, &[text_run(text, FontWeight::NORMAL, cx)], None)
        .width
}
/// How much taller a line of `size` px text at `line_height` gets at the
/// chosen font size: what the interface's content-sized boxes grew by, for
/// heights written here in pixels (zero at the default size).
pub fn text_growth(size: f32, line_height: f32) -> Pixels {
    (font(size) - px(size)) * line_height
}
/// Sets the base font size `font` scales to; the caller applies the theme
/// again (the component font size follows) and redraws.
pub fn set_font_size(size: f32) {
    if size.is_finite() && size > 0. {
        FONT_SCALE.set(size / base_font_size());
    }
}
#[cfg(feature = "models")]
#[doc(hidden)]
pub use crate::models::heat::heat_alpha;
/// The interface's slower motion, 250 ms on the Fluent move curve; still under reduced motion.
pub fn transition_slow(cx: &App) -> gpui_kit::base::motion::Transition {
    crate::design::timing::transition(crate::design::timing::NAVIGATION, cx)
}
pub fn transition() -> gpui_kit::base::motion::Transition {
    gpui_kit::base::motion::Transition::new(motion_duration())
}
/// A CSS cubic-bezier timing function sampled at `t`.
pub fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    // Reversals sample the previous position exactly on the first frame.
    if t == 0. || t == 1. {
        return t;
    }
    let curve = |a: f32, b: f32, s: f32| {
        let u = 1. - s;
        3. * u * u * s * a + 3. * u * s * s * b + s * s * s
    };
    // Solve x(s) = t by bisection; the curves used here are monotonic in x.
    let (mut low, mut high) = (0f32, 1f32);
    for _ in 0..24 {
        let mid = (low + high) / 2.;
        if curve(x1, x2, mid) < t {
            low = mid;
        } else {
            high = mid;
        }
    }
    curve(y1, y2, (low + high) / 2.)
}
/// `from` moved toward `to` by `t`, the way CSS animates and `color-mix`es
/// colours: premultiplied sRGB, alpha included. (`Hsla::blend` keeps the
/// first colour's alpha, so it cannot bring a translucent stroke to the accent.)
pub fn mix(from: Hsla, to: Hsla, t: f32) -> Hsla {
    let (a, b) = (Rgba::from(from), Rgba::from(to));
    let t = t.clamp(0., 1.);
    let alpha = a.a + (b.a - a.a) * t;
    if alpha <= 0. {
        return Hsla::transparent_black();
    }
    let channel = |x: f32, y: f32| (x * a.a + (y * b.a - x * a.a) * t) / alpha;
    Rgba {
        r: channel(a.r, b.r),
        g: channel(a.g, b.g),
        b: channel(a.b, b.b),
        a: alpha,
    }
    .into()
}
/// Fluent's decelerating entrance curve.
pub fn ease_out(t: f32) -> f32 {
    bezier(0.1, 0.9, 0.2, 1., t)
}
/// The page's entrance, which slides in without fading: an ease-out cubic.
/// Fluent's entrance curve leaves the move to a fade and front-loads it: a
/// page drawn in place at once jumped most of the way in its first frames,
/// then crept the last pixels.
pub fn ease_enter(t: f32) -> f32 {
    bezier(0.33, 1., 0.68, 1., t)
}
/// Fluent's accelerating exit curve.
pub fn ease_in(t: f32) -> f32 {
    bezier(0.7, 0., 1., 0.5, t)
}
/// Fluent's curve for things moving between two places.
pub fn ease_move(t: f32) -> f32 {
    bezier(0.33, 0., 0.1, 1., t)
}
/// A transition of `ms` milliseconds on one of the curves above.
pub fn fluent(ms: u64, curve: fn(f32) -> f32) -> gpui_kit::base::motion::Transition {
    gpui_kit::base::motion::Transition::new(crate::motion::duration(
        std::time::Duration::from_millis(ms),
    ))
    .ease(curve)
}
pub fn motion_duration() -> std::time::Duration {
    crate::motion::duration(crate::design::timing::CONTROL)
}
pub fn parse_color(css: &str) -> Hsla {
    if let Some(hex) = css.strip_prefix('#') {
        return rgb(u32::from_str_radix(hex, 16).expect("theme hex color")).into();
    }
    let components = css
        .strip_prefix("rgb(")
        .and_then(|s| s.strip_suffix(')'))
        .expect("theme RGB color")
        .split_whitespace()
        .filter(|p| *p != "/")
        .map(|p| p.parse::<f32>().expect("theme color component"))
        .collect::<Vec<_>>();
    Rgba {
        r: components[0] / 255.,
        g: components[1] / 255.,
        b: components[2] / 255.,
        a: components.get(3).copied().unwrap_or(1.),
    }
    .into()
}
/// A product icon in `color`: the Lucide icon named for it (`assets`), in
/// the interface's stroke.
pub fn icon(name: &str, color: Hsla) -> Icon {
    glyph(name).text_color(color)
}
/// An icon in the text colour around it (`currentColor`), following hover.
/// In a right-to-left interface a chevron points the other way: what it
/// leads to (a submenu, a collapsed row's children, the next page) lies to
/// its left.
pub fn glyph(name: &str) -> Icon {
    Icon::empty().path(super::assets::icon_path(name)).size_4()
}
#[cfg(feature = "models")]
#[doc(hidden)]
pub use crate::models::value_format::cpu;
/// Memory in the chosen byte units (`ByteUnit::memory`).
pub fn memory(value: f64) -> String {
    ByteUnit::current().memory_with(value, std::convert::identity)
}
/// A size or, with `rate`, a rate in the chosen byte units; idle rates show a bare 0.
pub fn bytes(value: f64, rate: bool) -> String {
    if rate {
        ByteUnit::current().rate_with(value, std::convert::identity)
    } else {
        ByteUnit::current().size_with(value, std::convert::identity)
    }
}
/// An idle rate with its unit: "0 KB/s", or "0 Kbps" in bits.
pub fn idle_rate(bits: bool) -> String {
    if bits {
        "0 Kbps".into()
    } else {
        ByteUnit::current().rate_shown_with(0., std::convert::identity)
    }
}
pub fn network(value: f64, bits: bool) -> String {
    if !bits {
        return bytes(value, true);
    }
    let mut amount = value * 8.;
    let mut unit = 0;
    let units = ["b/s", "Kbps", "Mbps", "Gbps", "Tbps"];
    while amount >= 1000. && unit + 1 < units.len() {
        amount /= 1000.;
        unit += 1;
    }
    format!("{amount:.1} {}", units[unit])
}

/// GPUI and DWM present independently. Keep the current native backdrop
/// underneath the window until an opaque frame covers the entire client area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Backdrop {
    mode: ThemeMode,
    native: Material,
    target: Material,
    enabled: bool,
}

impl Backdrop {
    fn pending(self) -> bool {
        self.native != self.target
    }

    fn cover_opacity(self) -> f32 {
        if self.pending() {
            1.
        } else {
            backdrop_opacity(self.target)
        }
    }
}

#[derive(Default)]
struct Materials(HashMap<WindowId, Backdrop>);
impl Global for Materials {}
pub(crate) fn init_materials(cx: &mut App) {
    cx.set_global(Materials::default());
    #[cfg(windows)]
    transparency::init(cx);
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<Materials>().0.remove(&id);
    })
    .detach();
}
fn backdrop(w: &Window, cx: &App) -> Option<Backdrop> {
    cx.try_global::<Materials>()?
        .0
        .get(&w.window_handle().window_id())
        .copied()
}

pub(crate) fn uses_acrylic(w: &Window, cx: &App) -> bool {
    backdrop(w, cx).is_some_and(|state| state.target == Material::Acrylic)
}

pub fn has_material(w: &Window, cx: &App) -> bool {
    backdrop(w, cx).is_some_and(|state| state.target != Material::Solid)
}

fn backdrop_opacity(material: Material) -> f32 {
    // DWM already supplies the tint and lighting. Only the switch between
    // two backdrops needs an opaque cover (see Backdrop::cover_opacity).
    match material {
        Material::Solid => 1.,
        Material::Mica | Material::MicaAlt | Material::Acrylic => 0.,
    }
}

#[cfg(all(windows, feature = "ui-tests"))]
#[derive(Default)]
struct SuppressTransparency(bool);
#[cfg(all(windows, feature = "ui-tests"))]
impl Global for SuppressTransparency {}

/// Exercise the reduced-transparency path without changing Windows settings.
/// Clearing this flag never overrides a restriction imposed by Windows.
#[cfg(all(windows, feature = "ui-tests"))]
#[doc(hidden)]
pub fn simulate_reduced_transparency(disabled: bool, cx: &mut App) {
    cx.set_global(SuppressTransparency(disabled));
    cx.refresh_windows();
}

#[cfg(all(windows, feature = "ui-tests"))]
struct RejectBackdrop(WindowId);
#[cfg(all(windows, feature = "ui-tests"))]
impl Global for RejectBackdrop {}

/// Make the next native backdrop request fail only for the specified test window.
#[cfg(all(windows, feature = "ui-tests"))]
#[doc(hidden)]
pub fn reject_next_backdrop(w: &Window, cx: &mut App) {
    cx.set_global(RejectBackdrop(w.window_handle().window_id()));
}

/// Whether the system permits background effects. This is separate from the
/// Windows build check and from the application's own high-contrast theme.
pub fn system_transparency(cx: &App) -> bool {
    #[cfg(windows)]
    {
        #[cfg(feature = "ui-tests")]
        if cx
            .try_global::<SuppressTransparency>()
            .is_some_and(|setting| setting.0)
        {
            return false;
        }
        cx.is_test() || transparency::allowed(cx)
    }
    #[cfg(not(windows))]
    {
        let _ = cx;
        false
    }
}

fn requested_material(enabled: bool, cx: &App) -> Material {
    if enabled && system_transparency(cx) {
        ThemeStyle::current().effective_material()
    } else {
        Material::Solid
    }
}

impl ThemeStyle {
    /// Choose a swap chain before applying this style to a newly opened window.
    pub fn preferred_background(self) -> WindowBackgroundAppearance {
        if supports_mica() && self.effective_material() != Material::Solid {
            // Both materials use DWM. Blurred would additionally enable the
            // legacy accent policy, which competes with the DWM backdrop.
            WindowBackgroundAppearance::MicaBackdrop
        } else {
            WindowBackgroundAppearance::Opaque
        }
    }
}

/// Choose a backdrop before the platform creates its swap chain. Call
/// [`mica`] on the resulting window to pair the root surface with this setting.
pub fn preferred_background() -> WindowBackgroundAppearance {
    ThemeStyle::current().preferred_background()
}

/// Windows 11 22H2 introduced the system backdrop type used by GPUI.
/// A solid swap chain ignores alpha, so it must retain a painted background.
pub fn supports_mica() -> bool {
    #[cfg(windows)]
    {
        static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *AVAILABLE.get_or_init(|| windows_version::OsVersion::current().build >= 22621)
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(not(windows))]
fn sync_backdrop(_: &Window, _: bool, _: Material) -> bool {
    false
}

#[cfg(windows)]
fn sync_backdrop(w: &Window, dark: bool, material: Material) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::{
        Foundation::HWND,
        Graphics::Dwm::{
            DWMSBT_MAINWINDOW, DWMSBT_NONE, DWMSBT_TABBEDWINDOW, DWMSBT_TRANSIENTWINDOW,
            DWMWA_SYSTEMBACKDROP_TYPE, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        },
    };
    let Ok(handle) = HasWindowHandle::window_handle(w) else {
        return false;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return false;
    };
    let hwnd = HWND(win.hwnd.get() as *mut _);
    let mode = i32::from(dark);
    let kind = match material {
        Material::Acrylic => DWMSBT_TRANSIENTWINDOW,
        Material::Mica => DWMSBT_MAINWINDOW,
        Material::MicaAlt => DWMSBT_TABBEDWINDOW,
        Material::Solid => DWMSBT_NONE,
    };
    // SAFETY: the borrowed GPUI window owns the HWND for both synchronous
    // calls. DWM reads a BOOL and a DWM_SYSTEMBACKDROP_TYPE, respectively.
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            std::ptr::from_ref(&mode).cast(),
            std::mem::size_of_val(&mode) as u32,
        );
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            std::ptr::from_ref(&kind).cast(),
            std::mem::size_of_val(&kind) as u32,
        )
        .is_ok()
    }
}

/// Permit native window transitions, or suppress them for this window only.
/// DWM retains control of the user's system-wide animation preference.
pub fn window_transitions(enabled: bool, w: &Window, cx: &App) -> bool {
    #[cfg(windows)]
    {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        use windows::Win32::{
            Foundation::HWND,
            Graphics::Dwm::{DWMWA_TRANSITIONS_FORCEDISABLED, DwmSetWindowAttribute},
        };
        if cx.is_test() {
            return false;
        }
        let Ok(handle) = HasWindowHandle::window_handle(w) else {
            return false;
        };
        let RawWindowHandle::Win32(win) = handle.as_raw() else {
            return false;
        };
        let disabled = i32::from(!enabled);
        // SAFETY: GPUI owns this live HWND and DWM reads one BOOL synchronously.
        unsafe {
            DwmSetWindowAttribute(
                HWND(win.hwnd.get() as *mut _),
                DWMWA_TRANSITIONS_FORCEDISABLED,
                std::ptr::from_ref(&disabled).cast(),
                std::mem::size_of_val(&disabled) as u32,
            )
            .is_ok()
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (enabled, w, cx);
        false
    }
}

fn sync_material(w: &mut Window, cx: &mut App) {
    if let Some(state) = backdrop(w, cx)
        && (state.mode != cx.theme().mode || state.target != requested_material(state.enabled, cx))
    {
        mica(state.enabled, w, cx);
    }
}

fn commit_backdrop(mut state: Backdrop, w: &mut Window, cx: &mut App) {
    if state.native == Material::Solid && state.target != Material::Solid {
        // Enable alpha on windows created opaque. Never switch the GPUI
        // renderer back to opaque while a translucent frame is visible.
        w.set_background_appearance(WindowBackgroundAppearance::MicaBackdrop);
    }
    let dark = state.mode == ThemeMode::Dark;
    #[cfg(all(windows, feature = "ui-tests"))]
    let rejected = cx
        .try_global::<RejectBackdrop>()
        .is_some_and(|reject| reject.0 == w.window_handle().window_id());
    #[cfg(all(windows, feature = "ui-tests"))]
    if rejected {
        cx.remove_global::<RejectBackdrop>();
    }
    #[cfg(not(all(windows, feature = "ui-tests")))]
    let rejected = false;
    if rejected || !sync_backdrop(w, dark, state.target) {
        // A failed replacement leaves DWM's previous backdrop installed.
        // Clear it once while the opaque cover is up, even if DWM may still
        // be unavailable. The cover stays solid until an explicit retry.
        if state.native != Material::Solid && state.target != Material::Solid {
            let _ = sync_backdrop(w, dark, Material::Solid);
        }
        state.target = Material::Solid;
        state.enabled = false;
    }
    state.native = state.target;
    cx.global_mut::<Materials>()
        .0
        .insert(w.window_handle().window_id(), state);
    w.refresh();
}

/// Opt in per window. If Windows cannot provide a backdrop, retain a solid root.
pub fn mica(enabled: bool, w: &mut Window, cx: &mut App) {
    if cx.is_test() || !supports_mica() {
        return;
    }
    let mode = cx.theme().mode;
    let target = requested_material(enabled, cx);
    let Some(previous) = backdrop(w, cx) else {
        commit_backdrop(
            Backdrop {
                mode,
                native: Material::Solid,
                target,
                enabled,
            },
            w,
            cx,
        );
        return;
    };
    let next = Backdrop {
        mode,
        target,
        enabled,
        ..previous
    };
    if previous == next {
        return;
    }
    if !next.pending() && previous.mode != mode {
        commit_backdrop(next, w, cx);
    } else {
        cx.global_mut::<Materials>()
            .0
            .insert(w.window_handle().window_id(), next);
        w.refresh();
    }
}

pub(crate) fn window_fill(w: &Window, cx: &App) -> Hsla {
    // The root owns the entire transition, including the opaque end point.
    if backdrop(w, cx).is_some() {
        transparent_black()
    } else {
        Palette::current(cx).background
    }
}

#[cfg(test)]
mod contrast_tests {
    use super::{
        Material, ThemeStyle, accent_ink, backdrop_opacity, black, contrast_ratio, luminance, rgb,
        token, white,
    };

    #[test]
    fn emphasized_actions_keep_contrast_during_hover_and_press() {
        for dark in [false, true] {
            for (fill, preferred) in [("accent", "on-accent"), ("danger", "on-danger")] {
                let fill = token(fill, dark);
                let ink = super::legible_ink(fill, token(preferred, dark));
                let (hover, press) = super::action_fills(fill, ink);
                assert_ne!(hover, press);
                for state in [fill, hover, press] {
                    assert!(contrast_ratio(state, ink) >= 4.5);
                }
            }
        }
    }

    #[test]
    fn native_materials_have_no_steady_cover_and_are_opaque_while_switching() {
        for target in [Material::Mica, Material::MicaAlt, Material::Acrylic] {
            let mut state = super::Backdrop {
                mode: super::ThemeMode::Light,
                native: Material::Solid,
                target,
                enabled: true,
            };
            assert_eq!(state.cover_opacity(), 1.);
            state.native = target;
            assert_eq!(state.cover_opacity(), 0.);
            state.target = Material::Solid;
            assert_eq!(state.cover_opacity(), 1.);
        }
        assert_eq!(backdrop_opacity(Material::Solid), 1.);
    }

    #[test]
    fn acrylic_text_is_protected_locally_at_all_supported_opacities() {
        use super::MaterialLayer::{Card, Frame, Inset};
        for dark in [false, true] {
            for opacity in [30, 50, 75, 100, 125, 150, 180] {
                let palette = |layer: super::MaterialLayer, parent| {
                    let [fill, strong] = layer.fills(dark, opacity);
                    let mut p = super::Palette {
                        dark,
                        layer: fill,
                        layer_strong: strong,
                        ink: token("ink", dark),
                        muted: token("ink-2", dark),
                        faint: token("ink-3", dark),
                        danger: token("danger", dark),
                        on_danger: token("on-danger", dark),
                        ..Default::default()
                    };
                    p.protect_acrylic_text(layer, parent);
                    p
                };
                let card = palette(Card, None);
                for behind in [black(), white()] {
                    for p in [palette(Frame, None), card] {
                        assert!(contrast_ratio(p.on_danger, p.danger) >= 4.5);
                        for fill in [p.layer, p.layer_strong] {
                            let surface = behind.blend(fill);
                            for ink in [p.ink, p.muted, p.faint, p.danger] {
                                assert!(
                                    contrast_ratio(ink, surface) >= 4.5,
                                    "dark={dark} opacity={opacity} surface={surface:?}"
                                );
                            }
                        }
                    }
                    // Segments and other inset controls can be direct children
                    // of an acrylic window as well as children of a card.
                    for base in [
                        None,
                        Some(card.layer),
                        Some(card.layer_strong),
                        Some(super::mix(card.layer, card.layer_strong, 0.5)),
                    ] {
                        let row = palette(Inset, base);
                        let card_fill = base.unwrap_or_else(super::transparent_black);
                        if opacity == 100 && base.is_some() {
                            assert_eq!([row.layer, row.layer_strong], Inset.fills(dark, opacity));
                        }
                        assert!(contrast_ratio(row.on_danger, row.danger) >= 4.5);
                        let surface = behind.blend(card_fill).blend(row.layer);
                        for fill in [surface, surface.blend(row.layer_strong)] {
                            for ink in [row.ink, row.muted, row.faint, row.danger] {
                                assert!(
                                    contrast_ratio(ink, fill) >= 4.5,
                                    "dark={dark} opacity={opacity} inset={fill:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn winui_frame_card_and_control_brushes_match_the_default_argb_values() {
        use super::MaterialLayer::{Card, Frame, Inset};
        let argb = |color: super::Hsla| {
            let c = super::Rgba::from(color);
            u32::from_be_bytes([c.a, c.r, c.g, c.b].map(|v| (v * 255.).round() as u8))
        };
        for (dark, frame, card, inset, control) in [
            (false, 0x80ffffff, 0xb3ffffff, 0x80f6f6f6, 0xb3ffffff),
            (true, 0x4c3a3a3a, 0x0dffffff, 0x08ffffff, 0x0fffffff),
        ] {
            assert_eq!(argb(Frame.fills(dark, 100)[0]), frame);
            assert_eq!(argb(Card.fills(dark, 100)[0]), card);
            assert_eq!(argb(Inset.fills(dark, 100)[0]), inset);
            assert_eq!(argb(token("control", dark)), control);
            assert_eq!(argb(token("layer", dark)), card);
        }
    }

    #[test]
    fn explicit_background_or_high_contrast_disables_acrylic() {
        let mut style = ThemeStyle::default();
        style.tokens.material = Material::Acrylic;
        assert_eq!(style.effective_material(), Material::Acrylic);
        style.high_contrast = true;
        assert_eq!(style.effective_material(), Material::Solid);
        style.high_contrast = false;
        style.dark.background = Some(super::ThemeColor::rgb(16, 16, 16));
        assert_eq!(style.effective_material(), Material::Solid);
    }

    #[test]
    fn accent_content_stays_legible_in_both_modes() {
        for dark in [true, false] {
            let primary = token("accent", dark);
            assert_eq!(accent_ink(primary, dark), token("on-accent", dark));
            for accent in [
                primary,
                white(),
                black(),
                rgb(0x898989).into(),
                rgb(0xfac800).into(),
            ] {
                let bg = luminance(accent);
                let foreground = luminance(accent_ink(accent, dark));
                assert!((bg.max(foreground) + 0.05) / (bg.min(foreground) + 0.05) >= 4.5);
            }
        }
    }
}
