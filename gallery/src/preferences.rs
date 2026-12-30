//! User preferences for the Gallery host. Library consumers own their own storage.
use super::locale::english as gallery_english;
use super::locale::tr;
use super::{Gallery, Section, View, theme, ui};
use gpui_kit::{
    component::{
        ThemeMode,
        input::{InputEvent, InputState},
    },
    *,
};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use ui::{fonts::FontRole, motion::FrameRate};

#[cfg(all(windows, feature = "ui-tests"))]
#[path = "material_check.rs"]
pub(super) mod material_check;
#[path = "settings_page.rs"]
mod page;
#[path = "theme_file.rs"]
mod theme_file;
pub(super) use page::render;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
enum Scheme {
    Light,
    Dark,
    #[default]
    System,
}

impl Scheme {
    fn mode(self, appearance: WindowAppearance) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::System => appearance.into(),
        }
    }
}

use ui::component::{WindowChrome, WindowStyle};
use ui::renderer::{Adapter, Graphics, adapters};

pub(super) fn style_labels() -> Vec<String> {
    WindowStyle::ALL
        .into_iter()
        .map(|style| {
            match style {
                WindowStyle::Card => tr("卡片式"),
                WindowStyle::Separated => tr("分隔式"),
                WindowStyle::Integrated => tr("一体式"),
            }
            .to_owned()
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct Options {
    pub(super) english: bool,
    scheme: Scheme,
    style: theme::ThemeStyle,
    pub(super) chrome: WindowChrome,
    pub(super) split_details: bool,
    font_size: u8,
    families: [Option<String>; 2],
    mica: bool,
    accent: bool,
    animations: bool,
    window_transitions: bool,
    pub(super) page_transitions: bool,
    motion: ui::motion::Preferences,
    frame_rate: FrameRate,
    hardware: bool,
    adapter: Option<Adapter>,
    pub(super) fps: bool,
    pub(super) developer_mode: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            english: false,
            scheme: Scheme::default(),
            style: Default::default(),
            chrome: Default::default(),
            split_details: false,
            font_size: 13,
            families: Default::default(),
            mica: false,
            accent: false,
            animations: true,
            window_transitions: true,
            page_transitions: true,
            motion: Default::default(),
            frame_rate: FrameRate::Auto,
            hardware: true,
            adapter: None,
            fps: true,
            developer_mode: false,
        }
    }
}

impl Options {
    fn load(path: &Path) -> io::Result<Self> {
        let bytes = match fs::read(path) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            other => other?,
        };
        let mut value: Self = serde_json::from_slice(&bytes)?;
        value.frame_rate = value.frame_rate.normalized();
        value.chrome.title_bar_height = value
            .chrome
            .title_bar_height
            .filter(|n| (32..=56).contains(n));
        value.chrome.content_margin = value.chrome.content_margin.filter(|n| *n <= 24);
        value.chrome.content_radius = value.chrome.content_radius.filter(|n| *n <= 24);
        if !(12..=16).contains(&value.font_size) {
            value.font_size = Self::default().font_size;
        }
        for name in &mut value.families {
            if name
                .as_ref()
                .is_some_and(|s| s.trim().is_empty() || s.len() > 512 || s.contains('\0'))
            {
                *name = None;
            }
        }
        Ok(value)
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        if let Err(error) = fs::rename(&tmp, path) {
            let _ = fs::remove_file(tmp);
            return Err(error);
        }
        Ok(())
    }

    fn select_material(&mut self, material: theme::Material) {
        self.style.tokens.material = material;
        self.mica = material != theme::Material::Solid;
    }

    fn enable_material(&mut self, enabled: bool) {
        self.mica = enabled;
        if enabled && self.style.tokens.material == theme::Material::Solid {
            self.style.tokens.material = theme::Material::Mica;
        }
    }
    fn material(&self) -> bool {
        self.mica && self.style.effective_material() != theme::Material::Solid
    }
    fn apply_theme(&self, w: &mut Window, cx: &mut App) {
        theme::set_font_size(self.font_size.into());
        for role in FontRole::ALL {
            theme::choose_font(role, self.families[role.index()].clone());
        }
        self.style.apply(self.scheme.mode(w.appearance()), w, cx);
    }

    // Legacy settings can name an indirect display path, or a LUID from a
    // previous boot. Follow the renderer's actual match only if the saved
    // path disappeared, never override an available same-model device.
    fn reconcile_adapter(&mut self, available: &[(Adapter, String)], active: Option<Adapter>) {
        let (Some(saved), Some(active)) = (self.adapter, active) else {
            return;
        };
        if self.hardware
            && saved.vendor_id == active.vendor_id
            && saved.device_id == active.device_id
            && saved
                .sub_sys_id
                .is_none_or(|id| Some(id) == active.sub_sys_id)
            && !available.iter().any(|(id, _)| *id == saved)
            && available.iter().any(|(id, _)| *id == active)
        {
            self.adapter = Some(active);
        }
    }

    fn graphics(&self) {
        match (self.hardware, self.adapter) {
            (false, _) => Graphics::Software,
            (true, None) => Graphics::Auto,
            (true, Some(adapter)) => Graphics::Adapter(adapter),
        }
        .select();
    }
}

fn path() -> Option<PathBuf> {
    let base = if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|p| PathBuf::from(p).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
    }?;
    Some(base.join("ElegantUI").join("gallery.json"))
}

#[derive(Default)]
pub(super) struct Profile {
    pub(super) options: Options,
    path: Option<PathBuf>,
    error: Option<String>,
}

impl Profile {
    pub(super) fn startup() -> Self {
        // Automated runs must neither read nor replace personal preferences.
        if std::env::args().nth(1).is_some_and(|a| {
            matches!(
                a.as_str(),
                "--record-snapshots"
                    | "--check-snapshots"
                    | "--check-cards"
                    | "--check-states"
                    | "--check-windows"
                    | "--check-accent"
                    | "--motion-tour"
                    | "--check-materials"
                    | "--check-flyouts"
                    | "--check-graphics"
                    | "--check-frames"
                    | "--inspect-tour"
                    | "--defaults"
            )
        }) {
            return Self::default();
        }
        let path = path();
        let (options, error) = match path.as_deref().map(Options::load) {
            Some(Ok(options)) => (options, None),
            Some(Err(error)) => (
                Options::default(),
                Some(local_fmt!(
                    "无法读取已保存的设置，已使用默认值。{error}",
                    "Could not load saved settings. Using defaults. {error}"
                )),
            ),
            None => (
                Options::default(),
                Some(tr("无法定位用户配置目录，设置仅在本次运行期间生效。").into()),
            ),
        };
        options.graphics();
        Self {
            options,
            path,
            error,
        }
    }

    pub(super) fn background(&self) -> WindowBackgroundAppearance {
        if self.options.material() {
            self.options.style.preferred_background()
        } else {
            WindowBackgroundAppearance::Opaque
        }
    }

    pub(super) fn install(&mut self, snapshots: bool, w: &mut Window, cx: &mut App) {
        self.options.apply_theme(w, cx);
        theme::mica(!snapshots && self.options.mica, w, cx);
        if self.options.accent && !ui::accent::follow(true, cx) {
            self.options.accent = false;
            self.error = Some(tr("系统强调色不可用，已使用主题默认色。").into());
        }
        ui::set_reduce_motion(!self.options.animations, cx);
        self.options.motion.apply(cx);
        self.options.frame_rate.apply(cx);
        ui::motion::measure_frames(self.options.fps && !snapshots, w, cx);
        theme::window_transitions(self.options.window_transitions, w, cx);
    }
}

pub(super) struct State {
    pub(super) profile: Profile,
    pub(super) query: Entity<InputState>,
    custom_rate: Entity<InputState>,
    _watch_rate: Subscription,
    _watch: Subscription,
    _appearance: Subscription,
    _display: Subscription,
    previous: Section,
    scroll: ScrollHandle,
    adapters: Vec<(Adapter, String)>,
}

impl State {
    #[cfg(all(test, feature = "ui-tests"))]
    pub(super) fn offset(&self) -> Pixels {
        self.scroll.offset().y
    }

    pub(super) fn new(profile: Profile, w: &mut Window, cx: &mut Context<View>) -> Self {
        let hz = match profile.options.frame_rate {
            FrameRate::Custom(value) => value,
            _ => 120,
        };
        let custom_rate = cx.new(|cx| {
            ui::component::NumberInput::state(
                f64::from(FrameRate::MIN_HZ)..=f64::from(FrameRate::MAX_HZ),
                1.,
                0,
                w,
                cx,
            )
            .default_value(hz.to_string())
        });
        let watch_rate = cx.subscribe_in(&custom_rate, w, |ui, field, event, w, cx| {
            let FrameRate::Custom(current) = ui.model().preferences.profile.options.frame_rate
            else {
                return;
            };
            let text = field.read(cx).value();
            let parsed = text.parse::<u16>().ok();
            let finish = matches!(event, InputEvent::Blur | InputEvent::PressEnter { .. });
            if !finish && !matches!(event, InputEvent::Change) {
                return;
            }
            let hz = parsed
                .unwrap_or(current)
                .clamp(FrameRate::MIN_HZ, FrameRate::MAX_HZ);
            if finish && text.as_ref() != hz.to_string() {
                field.update(cx, |input, cx| input.set_value(hz.to_string(), w, cx));
            }
            if (finish || parsed == Some(hz)) && hz != current {
                change(ui, w, cx, |p| p.frame_rate = FrameRate::Custom(hz));
            }
        });
        let query = cx.new(|cx| InputState::new(w, cx));
        let watch = cx.subscribe(&query, |ui, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                ui.close_select();
                ui.model().preferences.scroll.set_offset(Point::default());
                cx.notify();
            }
        });
        let appearance = cx.observe_window_appearance(w, |ui, w, cx| {
            let options = &ui.model().preferences.profile.options;
            if options.scheme == Scheme::System {
                options.apply_theme(w, cx);
            }
        });
        Self {
            profile,
            query,
            _watch: watch,
            custom_rate,
            _watch_rate: watch_rate,
            _appearance: appearance,
            _display: w.observe_window_display(|w, _| w.refresh()),
            previous: Section::All,
            scroll: ScrollHandle::new(),
            adapters: Vec::new(),
        }
    }
}

pub(super) fn toggle_page(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    ui.close_select();
    let state = ui.model_mut();
    state.hovered = None;
    let prefs = &mut state.preferences;
    if state.section == Section::Settings {
        state.section = prefs.previous;
    } else {
        prefs.previous = state.section;
        state.section = Section::Settings;
        prefs.scroll.set_offset(Point::default());
        if !cx.is_test() {
            prefs.adapters = adapters();
            prefs
                .profile
                .options
                .reconcile_adapter(&prefs.adapters, ui::renderer::active_adapter(w));
        }
    }
    prefs
        .query
        .update(cx, |field, cx| field.set_value("", w, cx));
    state.focus.focus(w, cx);
    cx.notify();
}

pub(super) fn toggle_sidebar(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    change(ui, w, cx, |s| {
        s.chrome.sidebar_collapsed = !s.chrome.sidebar_collapsed
    });
}

pub(super) fn toggle_theme(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    let dark = ui.palette().dark;
    change(ui, w, cx, |s| {
        s.scheme = if dark { Scheme::Light } else { Scheme::Dark }
    });
}
pub(super) fn animations(ui: &mut View, on: bool, w: &mut Window, cx: &mut Context<View>) {
    change(ui, w, cx, |s| s.animations = on);
}
pub(super) fn mica(ui: &mut View, on: bool, w: &mut Window, cx: &mut Context<View>) {
    change(ui, w, cx, |s| s.enable_material(on));
}
pub(super) fn accent(ui: &mut View, on: bool, w: &mut Window, cx: &mut Context<View>) {
    change(ui, w, cx, |s| s.accent = on);
}

fn change(ui: &mut View, w: &mut Window, cx: &mut Context<View>, edit: impl FnOnce(&mut Options)) {
    let profile = &mut ui.model_mut().preferences.profile;
    let previous = profile.options.clone();
    let next = &mut profile.options;
    edit(next);
    if previous.english != next.english {
        super::locale::apply(next.english, cx);
    }
    let before = ui::Palette::current(cx);
    // A backdrop change does not require rebuilding fonts, palette or metrics.
    let mut previous_style = previous.style;
    previous_style.tokens.material = next.style.tokens.material;
    if next.style != previous_style
        || next.scheme != previous.scheme
        || next.families != previous.families
        || next.font_size != previous.font_size
    {
        next.apply_theme(w, cx);
    } else if next.style.tokens.material != previous.style.tokens.material {
        theme::ThemeStyle::set_material(next.style.tokens.material, cx);
    }
    if next.accent != previous.accent && !ui::accent::follow(next.accent, cx) {
        next.accent = previous.accent;
        ui.notify_toast(ui::ToastKind::Error, tr("无法读取系统强调色"));
        cx.notify();
        return;
    }
    if next.scheme != previous.scheme && next.animations {
        theme::transition_from(before, w, cx);
    }
    if next.mica != previous.mica || next.style.tokens.material != previous.style.tokens.material {
        theme::mica(next.mica, w, cx);
    }
    if next.animations != previous.animations {
        ui::set_reduce_motion(!next.animations, cx);
    }
    if next.fps != previous.fps {
        ui::motion::measure_frames(next.fps, w, cx);
    }
    if next.frame_rate != previous.frame_rate {
        next.frame_rate.apply(cx);
    }
    if next.motion != previous.motion {
        next.motion.apply(cx);
    }
    if next.window_transitions != previous.window_transitions {
        theme::window_transitions(next.window_transitions, w, cx);
    }
    if (next.hardware, next.adapter) != (previous.hardware, previous.adapter) && !cx.is_test() {
        next.graphics();
        cx.refresh_windows();
    }
    if let Some(path) = &profile.path {
        profile.error = next.save(path).err().map(|err| {
            local_fmt!(
                "无法保存设置，本次更改仅在当前运行期间生效。{err}",
                "Could not save settings. Changes apply to this session only. {err}"
            )
        });
    }
    let language_changed = next.english != previous.english;
    if next.developer_mode != previous.developer_mode {
        let enabled = next.developer_mode;
        if let Some(inspector) = ui.model_mut().inspector.as_mut() {
            inspector.set_developer_mode(enabled);
        }
    }
    if language_changed {
        ui.close_select();
        ui.model_mut().switch_language(previous.english, w, cx);
    }
    cx.notify();
}

#[cfg(test)]
mod tests {
    use super::{Options, Scheme, ThemeMode, WindowAppearance, ui};
    use std::fs;
    #[test]
    fn migrated_gpu_choices_respect_explicit_devices_and_auto() {
        let gpu = |luid| {
            let mut id = super::Adapter::new(0x10de, 0x21c4);
            id.luid = Some(luid);
            id
        };
        let choices = [(gpu(1), "GPU".into()), (gpu(2), "GPU".into())];
        let mut options = Options::default();
        options.reconcile_adapter(&choices, Some(gpu(2)));
        assert_eq!(options.adapter, None);
        options.adapter = Some(gpu(3));
        options.reconcile_adapter(&choices, Some(gpu(2)));
        assert_eq!(options.adapter, Some(gpu(2)));
        options.reconcile_adapter(&choices, Some(gpu(1)));
        assert_eq!(options.adapter, Some(gpu(2)));
    }

    #[test]
    fn only_system_mode_tracks_appearance_changes() {
        for (appearance, expected) in [
            (WindowAppearance::Light, ThemeMode::Light),
            (WindowAppearance::Dark, ThemeMode::Dark),
            (WindowAppearance::VibrantLight, ThemeMode::Light),
            (WindowAppearance::VibrantDark, ThemeMode::Dark),
        ] {
            assert_eq!(Scheme::System.mode(appearance), expected);
            assert_eq!(Scheme::Light.mode(appearance), ThemeMode::Light);
            assert_eq!(Scheme::Dark.mode(appearance), ThemeMode::Dark);
        }
    }

    #[test]
    fn defaults_follow_system_and_saved_overrides_survive() {
        assert_eq!(Options::default().scheme, Scheme::System);
        for (json, expected) in [
            ("{}", Scheme::System),
            (r#"{"scheme":"light"}"#, Scheme::Light),
            (r#"{"scheme":"dark"}"#, Scheme::Dark),
        ] {
            assert_eq!(
                serde_json::from_str::<Options>(json).unwrap().scheme,
                expected
            );
        }
    }

    #[test]
    fn new_and_reset_windows_are_solid_and_explicit_choices_round_trip() {
        use super::theme::Material;
        assert_eq!(Material::default(), Material::Solid);
        for options in [Options::default(), serde_json::from_str("{}").unwrap()] {
            assert_eq!(options.style.tokens.material, Material::Solid);
            assert!(!options.material());
        }
        assert!(matches!(
            super::Profile::default().background(),
            super::WindowBackgroundAppearance::Opaque
        ));
        for material in [
            Material::Mica,
            Material::MicaAlt,
            Material::Acrylic,
            Material::Solid,
        ] {
            let mut options = Options::default();
            options.select_material(material);
            let saved = serde_json::to_vec(&options).unwrap();
            let loaded: Options = serde_json::from_slice(&saved).unwrap();
            assert_eq!(loaded.style.tokens.material, material);
            assert_eq!(loaded.material(), material != Material::Solid);
        }
    }

    #[test]
    fn re_enabling_a_solid_material_restores_a_supported_backdrop() {
        let mut options = Options::default();
        assert!(!options.material());
        options.enable_material(true);
        assert!(options.material());
        assert_eq!(options.style.tokens.material, super::theme::Material::Mica);
        options.style.high_contrast = true;
        assert!(!options.material());
    }

    #[test]
    fn retired_window_styles_migrate_without_losing_other_preferences() {
        for saved in ["{}", r#"{"chrome":{}}"#] {
            let restored: Options = serde_json::from_str(saved).unwrap();
            assert_eq!(restored.chrome.style, super::WindowStyle::Card);
        }
        for (legacy, expected, saved) in [
            ("integrated", super::WindowStyle::Integrated, "integrated"),
            ("immersive", super::WindowStyle::Integrated, "integrated"),
            ("fullHeightSidebar", super::WindowStyle::Card, "card"),
            ("tabbed", super::WindowStyle::Card, "card"),
            ("compact", super::WindowStyle::Card, "card"),
        ] {
            let restored: Options = serde_json::from_value(serde_json::json!({
                "scheme": "dark",
                "chrome": {
                    "style": legacy, "titleBarHeight": 44, "sidebarBorder": true,
                    "divider": true, "titleBar": "tabbed", "sidebar": "fullHeight"
                }
            }))
            .unwrap();
            assert_eq!(restored.scheme, Scheme::Dark);
            assert_eq!(restored.chrome.style, expected);
            assert_eq!(restored.chrome.title_bar_height, Some(44));
            assert_eq!(restored.chrome.sidebar_border, Some(true));
            assert_eq!(restored.chrome.divider, Some(true));
            let canonical = serde_json::to_value(restored).unwrap();
            assert_eq!(canonical["chrome"]["style"], saved);
            assert_eq!(canonical["chrome"]["titleBar"], "integrated");
            assert_eq!(canonical["chrome"]["sidebar"], "inline");
        }
    }

    #[test]
    fn preferences_survive_restart_and_reset() {
        let path = std::env::temp_dir().join(format!(
            "elegant-prefs-{}-{}.json",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let defaults = Options::default();
        assert_eq!(Options::load(&path).unwrap(), defaults);
        let custom = Options {
            scheme: Scheme::Dark,
            split_details: true,
            chrome: super::ui::component::WindowChrome {
                style: super::WindowStyle::Separated,
                title_bar_height: Some(48),
                divider: Some(true),
                sidebar_border: Some(false),
                title_bar: Some(ui::component::TitleBarStyle::Integrated),
                sidebar: Some(ui::component::WindowSidebar::Floating),
                sidebar_collapsed: true,
                content: Some(ui::component::WindowContent::Layer),
                content_margin: Some(16),
                content_radius: Some(12),
                content_border: Some(true),
            },
            frame_rate: super::FrameRate::Custom(165),
            font_size: 16,
            families: [Some("Segoe UI".into()), Some("Consolas".into())],
            animations: false,
            fps: false,
            developer_mode: true,
            ..defaults.clone()
        };
        custom.save(&path).unwrap();
        assert_eq!(Options::load(&path).unwrap(), custom);
        defaults.save(&path).unwrap();
        assert_eq!(Options::load(&path).unwrap(), defaults);
        fs::write(&path, r#"{"fontSize":0,"families":["",null]}"#).unwrap();
        assert_eq!(Options::load(&path).unwrap(), defaults);
        fs::write(
            &path,
            r#"{"chrome":{"style":"compact","titleBarHeight":1}}"#,
        )
        .unwrap();
        let restored = Options::load(&path).unwrap();
        assert_eq!(restored.chrome.title_bar_height, None);
        assert_eq!(restored.chrome, super::WindowChrome::default());
        assert_eq!(restored.chrome.height(), gpui_kit::px(36.));
        fs::write(&path, "{").unwrap();
        assert!(Options::load(&path).is_err());
        fs::remove_file(path).unwrap();
    }
}
