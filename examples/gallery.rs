//! Interactive component gallery. Run with cargo run --example gallery.
// Both branches use format! so placeholder mistakes fail the build.
macro_rules! local_fmt {
    ($zh:literal, $en:literal $(,$arg:expr)* $(,)?) => {{
        if gallery_english() {
            format!($en $(,$arg)*)
        } else {
            format!($zh $(,$arg)*)
        }
    }};
}

// Gallery owns the demo dependency. A normal library build never links it.
#[cfg(not(feature = "models"))]
#[path = "../src/models/mod.rs"]
pub mod models;
#[cfg(feature = "models")]
use elegant_ui::models;
#[path = "gallery/advanced.rs"]
mod advanced;
#[path = "gallery/api.rs"]
mod api;
#[cfg(all(test, feature = "ui-tests"))]
#[path = "gallery/branches.rs"]
mod branches;
#[path = "gallery/communication.rs"]
mod communication;
#[path = "gallery/controls.rs"]
mod controls;
#[path = "gallery/dialogs.rs"]
mod dialogs;
#[path = "gallery/essentials.rs"]
mod essentials;
#[path = "gallery/families.rs"]
mod families;
#[path = "gallery/fps.rs"]
mod fps;
#[cfg(feature = "ui-tests")]
#[path = "gallery/frame_check.rs"]
mod frame_check;
#[path = "gallery/general.rs"]
mod general;
#[path = "gallery/inputs.rs"]
mod inputs;
#[path = "gallery/locale.rs"]
mod locale;
use self::locale::tr;
#[path = "gallery/inspector.rs"]
mod inspector;
#[path = "gallery/integrations.rs"]
mod integrations;
#[path = "gallery/lab.rs"]
mod lab;
#[path = "gallery/layers.rs"]
mod layers;
#[path = "gallery/monitors.rs"]
mod monitors;
#[path = "gallery/more.rs"]
mod more;
#[cfg(all(test, feature = "ui-tests"))]
#[path = "gallery/motion_audit.rs"]
mod motion_audit;
#[cfg(feature = "ui-tests")]
#[path = "gallery/motion_tour.rs"]
mod motion_tour;
#[path = "gallery/patterns.rs"]
mod patterns;
#[path = "gallery/plots.rs"]
mod plots;
#[path = "gallery/preferences.rs"]
mod preferences;
#[path = "gallery/samples.rs"]
mod samples;
#[path = "gallery/suite.rs"]
mod suite;
#[path = "gallery/tables.rs"]
mod tables;
#[path = "gallery/transitions.rs"]
mod transitions;
#[cfg(feature = "ui-tests")]
#[path = "gallery/visual.rs"]
mod visual;

use elegant_ui::{
    self as ui, ButtonExt as _, Palette, ToastKind, Tone, icon, scrollbar, theme, widgets,
};
use gpui_kit::{
    base::Button,
    component::{
        WindowExt,
        input::{InputEvent, InputState},
    },
    prelude::FluentBuilder as _,
    *,
};
use samples::ENTRIES;
use std::{collections::HashSet, rc::Rc};
use ui::component::{WindowChrome, WindowFrame};

type View = ui::Surface<Gallery>;
const SIDE: f32 = 202.;
// The caption and navigation share a leading edge and a fixed icon column.
const NAV_EDGE: Pixels = ui::design::space::COMPACT;
const NAV_ITEM_PAD: Pixels = ui::design::space::ICON_TEXT;
const NAV_LABEL_GAP: Pixels = ui::design::space::FIELD;
const PAGE_INSET_Y: Pixels = ui::design::space::CONTROL;

fn page_header_height(chrome: WindowChrome, w: &Window) -> Pixels {
    // Align the search field with the first navigation row, including the
    // content stroke. The same height drives the virtualized viewport.
    let border = w.pixel_snap(chrome.content_border_width());
    ui::design::navigation::ROW + (PAGE_INSET_Y - border) * 2.
}

// Total distance from the sidebar or window edge, including the frame.
const GUTTER: f32 = 26.;
fn page_gutter(chrome: WindowChrome) -> Pixels {
    (px(GUTTER) - chrome.content_inset()).max(ui::design::space::CONTROL)
}

fn page_size(chrome: WindowChrome, w: &Window) -> Size<Pixels> {
    chrome.content_size(w.viewport_size(), metrics::extent(SIDE))
}

fn narrow_toolbar(chrome: WindowChrome, w: &Window) -> bool {
    page_size(chrome, w).width < metrics::extent(740.)
}
const GAP: f32 = 16.;
const MIN_WINDOW_WIDTH: f32 = 820.;
const LIST_LABEL: f32 = 264.;
const MIN_CARD: f32 = 258.;
use ui::design::layout::{
    self as metrics, CARD_FOOTER as FOOTER_HEIGHT, PREVIEW as PREVIEW_HEIGHT,
};
const BORDER: f32 = 1.;
const LIST_GAP: f32 = 8.;
fn list_height(category: Category) -> f32 {
    f32::from(metrics::extent(match category {
        Category::Basic | Category::Layers => 92.,
        Category::Navigation | Category::Feedback => 104.,
        Category::Data => PREVIEW_HEIGHT,
        Category::Tables | Category::Monitors | Category::Advanced => 136.,
        _ => 128.,
    }))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Category {
    Basic,
    Form,
    Navigation,
    Feedback,
    Data,
    Layers,
    Tables,
    Motion,
    Patterns,
    Monitors,
    Api,
    Advanced,
    General,
    Communication,
}
impl Category {
    const ALL: [Self; 14] = [
        Self::General,
        Self::Communication,
        Self::Api,
        Self::Advanced,
        Self::Basic,
        Self::Form,
        Self::Navigation,
        Self::Feedback,
        Self::Data,
        Self::Layers,
        Self::Tables,
        Self::Motion,
        Self::Patterns,
        Self::Monitors,
    ];
    fn count(self) -> usize {
        static COUNTS: std::sync::LazyLock<[usize; Category::ALL.len()]> =
            std::sync::LazyLock::new(|| {
                let mut counts = [0; Category::ALL.len()];
                for entry in ENTRIES {
                    counts[entry.category as usize] += 1;
                }
                counts
            });
        COUNTS[self as usize]
    }

    fn label(self) -> &'static str {
        match self {
            Self::General => tr("通用控件"),
            Self::Communication => tr("消息与协作"),
            Self::Api => tr("接口与性能"),
            Self::Advanced => tr("高级组件"),
            Self::Basic => tr("基础元素"),
            Self::Form => tr("表单输入"),
            Self::Navigation => tr("导航与布局"),
            Self::Feedback => tr("状态与反馈"),
            Self::Data => tr("图表与时间"),
            Self::Layers => tr("菜单与弹层"),
            Self::Tables => tr("表格与列表"),
            Self::Motion => tr("动效与手势"),
            Self::Patterns => tr("组合界面"),
            Self::Monitors => tr("监控面板"),
        }
    }
    fn glyph(self) -> &'static str {
        match self {
            Self::General => "SettingsIcon",
            Self::Communication => "ChatIcon",
            Self::Api => "MonoFontIcon",
            Self::Advanced => "AppIcon",
            Self::Basic => "ComponentsIcon",
            Self::Form => "KeyboardIcon",
            Self::Navigation => "PanelIcon",
            Self::Feedback => "BellIcon",
            Self::Data => "ChartLineIcon",
            Self::Layers => "LayersIcon",
            Self::Tables => "ColumnsIcon",
            Self::Motion => "PointerIcon",
            Self::Patterns => "DashboardIcon",
            Self::Monitors => "GaugeIcon",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Section {
    All,
    Favorites,
    Icons,
    Settings,
    Group(Category),
}
impl Section {
    fn title(self) -> &'static str {
        match self {
            Self::Settings => tr("设置"),
            Self::All => tr("组件画廊"),
            Self::Favorites => tr("我的收藏"),
            Self::Icons => tr("图标库"),
            Self::Group(category) => category.label(),
        }
    }
    fn glyph(self) -> &'static str {
        match self {
            Self::Settings => "SettingsIcon",
            Self::All => "AppsIcon",
            Self::Favorites => "StarIcon",
            Self::Icons => "SparkleIcon",
            Self::Group(category) => category.glyph(),
        }
    }
    fn includes(self, entry: &Entry, favorites: &HashSet<&'static str>) -> bool {
        match self {
            Self::All => true,
            Self::Favorites => favorites.contains(entry.id),
            Self::Settings | Self::Icons => false,
            Self::Group(category) => category == entry.category,
        }
    }
}

struct Entry {
    module: &'static str,
    file: &'static str,
    id: &'static str,
    title: &'static str,
    api: &'static str,
    description: &'static str,
    category: Category,
    render: fn(&View, &mut Window, &mut Context<View>) -> AnyElement,
}
impl Entry {
    fn display_title(&self) -> &'static str {
        if locale::english() {
            locale::entry(self.id).0
        } else {
            self.title
        }
    }
    /// The English title often spells out exactly the API name. In that
    /// case the category is more useful than a second identical caption.
    fn title_repeats_api(&self) -> bool {
        fn normalized(s: &str) -> impl Iterator<Item = u8> + '_ {
            s.bytes()
                .filter(u8::is_ascii_alphanumeric)
                .map(|b| b.to_ascii_lowercase())
        }
        locale::english() && normalized(self.display_title()).eq(normalized(self.api))
    }

    fn display_description(&self) -> &'static str {
        if locale::english() {
            locale::entry(self.id).1
        } else {
            self.description
        }
    }
    fn matches(&self, query: &[String]) -> bool {
        query.iter().all(|term| {
            [
                self.id,
                self.title,
                self.api,
                self.category.label(),
                self.description,
                locale::entry(self.id).0,
                locale::entry(self.id).1,
            ]
            .iter()
            .any(|field| ui::search_fold::contains(field, term))
        })
    }

    /// Top-level demo functions are formatted by rustfmt. The catalog test
    /// checks these boundaries so the visible source cannot silently disappear.
    fn source(&self) -> &'static str {
        let file = self.file;
        let signature = format!("fn {}(", self.id);
        file.find(&signature)
            .and_then(|start| {
                file[start..]
                    .find("\n}")
                    .map(|end| &file[start..start + end + 2])
            })
            .unwrap_or_default()
    }
}

// Localized data is often held by a long-lived entity, not rendered from
// labels each frame. Create the second set lazily and keep each language's
// drafts while sharing navigation, preferences and the current inspector.
struct ExampleData {
    integrations: integrations::State,
    advanced: advanced::State,
    suite: Box<suite::State>,
    controls: controls::State,
    essentials: essentials::State,
    more: more::State,
    inputs: inputs::State,
    layers: layers::State,
    tables: tables::State,
    patterns: patterns::State,
}
impl ExampleData {
    fn new(window: &mut Window, cx: &mut Context<View>) -> Self {
        Self {
            integrations: integrations::State::new(window, cx),
            advanced: advanced::State::new(window, cx),
            suite: Box::new(suite::State::new(window, cx)),
            controls: controls::State::new(window, cx),
            essentials: essentials::State::new(window, cx),
            more: more::State::new(window, cx),
            inputs: inputs::State::new(window, cx),
            layers: Default::default(),
            tables: tables::State::new(window, cx),
            patterns: patterns::State::new(window, cx),
        }
    }
}

impl Gallery {
    fn switch_language(&mut self, previous: bool, w: &mut Window, cx: &mut Context<View>) {
        self.examples.suite.cancel_pending();
        let other = self
            .alternate
            .get_or_insert_with(|| Box::new(ExampleData::new(w, cx)));
        std::mem::swap(&mut self.examples, other);
        if let Some(lab) = &mut self.inspector {
            lab.switch_language(previous, w, cx);
        }
    }
}

struct Gallery {
    inspector: Option<Box<inspector::Inspector>>,
    preferences: Box<preferences::State>,
    fps: Entity<fps::FrameMeter>,
    entrance: transitions::Entrance,
    hovered: Option<&'static str>,
    favorite_change: Option<(&'static str, std::time::Instant)>,
    examples: Box<ExampleData>,
    alternate: Option<Box<ExampleData>>,
    api: api::State,
    general: general::State,
    communication: communication::State,
    families: Box<families::State>,
    dialogs: dialogs::State,
    plots: plots::State,
    monitors: monitors::State,
    section: Section,
    detail: Option<&'static Entry>,
    favorites: HashSet<&'static str>,
    list: bool,
    search: Entity<InputState>,
    _input_changes: Subscription,
    focus: FocusHandle,
    navigation_scroll: ScrollHandle,
    catalog_scroll: ScrollHandle,
    detail_scroll: ScrollHandle,
    source_scroll: ScrollHandle,
    // Each preview retains the same state when opened in the detail view.
    text: Entity<InputState>,
    switches: [bool; 3],
    period: SharedString,
    format: SharedString,
    icons: [bool; 4],
    gauge: usize,
    tab: usize,
    sync: bool,
    zoom: usize,
    expanded: bool,
    loading_preview: Option<Task<()>>,
    tile: Option<String>,
    rows: UniformListScrollHandle,
    sort: ui::table::Sort,
    row: Option<SharedString>,
}

/// Keep the human-readable index and links in sync with the same registry that
/// drives search, preview, source and the rendering tests.
fn index_markdown() -> String {
    use std::fmt::Write as _;
    let mut doc = if locale::english() {
        format!(
            "# Gallery example index\n\n[中文](GALLERY.md) · [Using the Gallery](docs/gallery-guide.en.md) · [Component reference](docs/components/README.md)\n\nBrowse {} categories, {} examples and {} searchable icon names. Several examples may demonstrate different uses of one control.\n\nRun `cargo run --locked --example gallery`. Choose English in Settings, press `Ctrl+F` or `Ctrl+K` to search, then open a card for a live preview and the Rust source. Press `Esc` to dismiss a popup or return to the index.\n\nSee the [minimal application](examples/minimal.rs) for an independent view. Reports, system actions and device readings use demo data. Copy actions write to the clipboard.\n",
            Category::ALL.len(),
            ENTRIES.len(),
            ui::assets::NAMES.len()
        )
    } else {
        let mut zh = format!(
            "# Gallery 交互示例索引\n\n[English](GALLERY.en.md) · [使用画廊](docs/gallery-guide.md) · [组件参考](docs/components/README.md)\n\n画廊含 {} 类、{} 个独立示例。同一控件可展示多种组合和交互。另有 {} 个可搜索的图标名称。\n\n",
            Category::ALL.len(),
            ENTRIES.len(),
            ui::assets::NAMES.len()
        );
        zh.push_str("运行 `cargo run --locked --example gallery`。在“全部组件”下按 `Ctrl+F` 或 `Ctrl+K` 搜索示例名或英文标识，点击卡片名称查看放大预览和渲染函数。使用 `Esc` 退出弹层或返回目录。\n\n");
        zh.push_str("示例引用的状态定义在相应源文件和 [画廊主程序](examples/gallery.rs) 内。独立接入可参考 [普通 GPUI 视图](examples/minimal.rs)。系统操作、设备指标和报告使用示例数据。复制按钮会写入剪贴板。\n");
        zh
    };
    for category in Category::ALL {
        let entries = ENTRIES.iter().filter(|e| e.category == category);
        let count = entries.clone().count();
        let (label, columns) = if locale::english() {
            (
                format!("{} ({count})", category.label()),
                "| Example | API | Try it |",
            )
        } else {
            (
                format!("{}（{count}）", category.label()),
                "| 示例 | 英文标识 | 交互 |",
            )
        };
        writeln!(doc, "\n## {label}\n\n{columns}\n| --- | --- | --- |").unwrap();
        for entry in entries {
            let marker = format!("fn {}(", entry.id);
            let line = entry
                .file
                .lines()
                .position(|s| s.contains(&marker))
                .expect("registered demo")
                + 1;
            writeln!(
                doc,
                "| [{}](examples/gallery/{}.rs#L{line}) | {} | {} |",
                entry.display_title(),
                entry.module,
                entry.api,
                entry.display_description()
            )
            .unwrap();
        }
    }
    doc
}
struct Launch {
    id: &'static str,
    decorate: fn(AnyElement, Palette) -> AnyElement,
}
impl Global for Launch {}

/// Entry point used by generated examples that need the Gallery's demo models.
pub fn run_demo(id: &'static str, decorate: fn(AnyElement, Palette) -> AnyElement) {
    run(Some(Launch { id, decorate }), None);
}

/// Open a copied showcase program in its original Gallery language.
/// The standalone preview never writes to the Gallery's saved preferences.
pub fn run_demo_localized(
    id: &'static str,
    language: &str,
    decorate: fn(AnyElement, Palette) -> AnyElement,
) {
    run(
        Some(Launch { id, decorate }),
        Some(language.starts_with("en")),
    );
}

pub fn main() {
    if std::env::args().nth(1).as_deref() == Some("--emit-inspector-catalog") {
        inspector::emit_catalog();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--emit-inspector-fixture") {
        inspector::emit_fixture();
        return;
    }
    run(None, None);
}

fn run(launch: Option<Launch>, language: Option<bool>) {
    if let Some(mode @ ("--index" | "--index-en")) = std::env::args().nth(1).as_deref() {
        print!("{}", locale::scoped(mode == "--index-en", index_markdown));
        return;
    }
    #[cfg(feature = "ui-tests")]
    if std::env::args().nth(1).as_deref() == Some("--check-frames") {
        ui::motion::trace::start();
    }
    let mut profile = if let Some(english) = language {
        let mut defaults = preferences::Profile::default();
        defaults.options.english = english;
        defaults
    } else {
        preferences::Profile::startup()
    };
    #[cfg(feature = "ui-tests")]
    if std::env::args().any(|arg| arg == "--english") {
        profile = preferences::Profile::default();
        profile.options.english = true;
    }
    #[cfg(all(windows, feature = "ui-tests"))]
    if std::env::args()
        .skip(1)
        .eq(["--check-states", "--software"])
    {
        ui::renderer::Graphics::Software.select();
    }
    ui::application().with_assets(ui::Assets).run(move |cx| {
        ui::init(cx);
        if let Some(launch) = launch {
            cx.set_global(launch);
        }
        locale::apply(profile.options.english, cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        #[cfg(feature = "ui-tests")]
        let snapshots = visual::Mode::requested().is_some();
        #[cfg(not(feature = "ui-tests"))]
        let snapshots = false;
        let options = WindowOptions {
            focus: !snapshots,
            app_owns_titlebar_drag: cfg!(windows),
            window_background: if snapshots {
                WindowBackgroundAppearance::Opaque
            } else {
                profile.background()
            },
            window_bounds: Some(WindowBounds::centered(None, size(px(1200.), px(808.)), cx)),
            window_min_size: Some(size(px(MIN_WINDOW_WIDTH), px(560.))),
            titlebar: Some(TitlebarOptions {
                title: Some("ElegantUI Gallery".into()),
                appears_transparent: cfg!(windows),
                ..Default::default()
            }),
            ..gpui_kit::component::TitleBar::window_options()
        };
        gpui_kit::open_window(options, cx, move |window, cx| {
            profile.install(snapshots, window, cx);
            let view = cx.new(|cx| create_gallery(profile, window, cx));
            #[cfg(feature = "ui-tests")]
            if std::env::args().nth(1).as_deref() == Some("--check-accent") {
                #[cfg(windows)]
                {
                    assert!(
                        ui::accent::follow(true, cx),
                        "Windows accent subscription unavailable"
                    );
                    assert!(ui::accent::enabled(cx));
                    assert!(ui::accent::follow(false, cx));
                    assert!(!ui::accent::enabled(cx));
                    assert!(ui::accent::follow(true, cx));
                    println!("ACCENT subscribed, replaced and closing with active watcher");
                }
                window.remove_window();
            } else if let Some(mode) = visual::Mode::requested() {
                visual::start(&view, window, cx, mode);
            } else if std::env::args().nth(1).as_deref() == Some("--motion-tour") {
                motion_tour::start(&view, window, cx);
            } else if std::env::args().nth(1).as_deref() == Some("--check-frames") {
                frame_check::start(&view, window, cx);
            }
            #[cfg(all(windows, feature = "ui-tests"))]
            if let Some(mode) = std::env::args().nth(1)
                && matches!(
                    mode.as_str(),
                    "--check-materials" | "--check-graphics" | "--check-flyouts"
                )
            {
                preferences::material_check::start(&view, window, cx, mode);
            }
            view
        })
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}

#[cfg(all(test, feature = "ui-tests"))]
fn gallery(window: &mut Window, cx: &mut Context<View>) -> View {
    create_gallery(preferences::Profile::default(), window, cx)
}

fn create_gallery(
    profile: preferences::Profile,
    window: &mut Window,
    cx: &mut Context<View>,
) -> View {
    let search = cx.new(|cx| InputState::new(window, cx));
    let text = cx.new(|cx| InputState::new(window, cx));
    let watch = cx.subscribe(&search, |ui, _, event, cx| {
        if matches!(event, InputEvent::Change) {
            ui.close_select();
            let state = ui.model_mut();
            state.detail = None;
            state.inspector = None;
            state.hovered = None;
            state.catalog_scroll.set_offset(Point::default());
            cx.notify();
        }
    });
    let focus = cx.focus_handle();
    focus.focus(window, cx);
    let state = Gallery {
        inspector: None,
        preferences: Box::new(preferences::State::new(profile, window, cx)),
        fps: cx.new(|_| fps::FrameMeter::default()),
        entrance: Default::default(),
        hovered: None,
        favorite_change: None,
        examples: Box::new(ExampleData::new(window, cx)),
        alternate: None,
        api: api::State::new(window, cx),
        general: Default::default(),
        communication: communication::State::new(window, cx),
        families: Box::new(families::State::new(window, cx)),
        dialogs: dialogs::State::new(window, cx),
        plots: Default::default(),
        monitors: Default::default(),
        section: Section::All,
        detail: cx
            .try_global::<Launch>()
            .and_then(|launch| ENTRIES.iter().find(|e| e.id == launch.id)),
        favorites: HashSet::new(),
        list: false,
        search,
        _input_changes: watch,
        focus,
        navigation_scroll: ScrollHandle::new(),
        catalog_scroll: ScrollHandle::new(),
        detail_scroll: ScrollHandle::new(),
        source_scroll: ScrollHandle::new(),
        text,
        switches: [true, false, false],
        period: "week".into(),
        format: "png".into(),
        icons: [true, false, false, false],
        gauge: 0,
        tab: 0,
        sync: true,
        zoom: 1,
        expanded: false,
        loading_preview: None,
        tile: None,
        rows: Default::default(),
        sort: Default::default(),
        row: None,
    };
    View::new(state, cx, render)
}

fn switch_section(ui: &mut View, section: Section, w: &mut Window, cx: &mut Context<View>) {
    ui.close_select();
    let state = ui.model_mut();
    state.inspector = None;
    state.hovered = None;
    state.section = section;
    state.detail = None;
    state.catalog_scroll.set_offset(Point::default());
    state
        .search
        .update(cx, |input, cx| input.set_value("", w, cx));
    state.focus.focus(w, cx);
    cx.notify();
}

fn open(ui: &mut View, entry: &'static Entry, w: &mut Window, cx: &mut Context<View>) {
    ui.close_select();
    let state = ui.model_mut();
    state.hovered = None;
    state.inspector = None;
    state.detail = Some(entry);
    state.detail_scroll.set_offset(Point::default());
    state.source_scroll.set_offset(Point::default());
    state.focus.focus(w, cx);
    cx.notify();
}
fn back(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    ui.close_select();
    ui.model_mut().inspector = None;
    ui.model_mut().detail = None;
    ui.model().focus.focus(w, cx);
    cx.notify();
}

fn shortcuts(ui: &mut View, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<View>) {
    if w.has_active_dialog(cx)
        || w.has_active_sheet(cx)
        || ui.select_in(w)
        || ui.panel_open()
        || ui.menu_open()
        || ui.model().examples.inputs.recorder.read(cx).active()
    {
        return;
    }
    let key = &event.keystroke;
    let settings = ui.model().section == Section::Settings;
    match key.key.as_str() {
        "," if key.modifiers.control || key.modifiers.platform => {
            preferences::toggle_page(ui, w, cx)
        }
        "escape" if settings => {
            let query = &ui.model().preferences.query;
            if query.read(cx).value().is_empty() {
                preferences::toggle_page(ui, w, cx);
            } else {
                query.update(cx, |input, cx| input.set_value("", w, cx));
            }
        }
        "k" | "f"
            if (key.modifiers.control || key.modifiers.platform)
                && !key.modifiers.shift
                && !key.modifiers.alt =>
        {
            if settings {
                ui.model().preferences.query.update(cx, |input, cx| {
                    input.focus(w, cx);
                    input.select_all(w, cx);
                });
                cx.stop_propagation();
                return;
            }
            if key.key == "f"
                && ui
                    .model()
                    .detail
                    .is_some_and(|entry| entry.id == "search_field")
            {
                ui.model().api.search.update(cx, |input, cx| {
                    input.focus(w, cx);
                    input.select_all(w, cx);
                });
                cx.stop_propagation();
                return;
            }
            if ui.model().detail.is_some() {
                back(ui, w, cx);
            }
            ui.model().search.update(cx, |input, cx| {
                input.focus(w, cx);
                input.select_all(w, cx);
            });
        }
        "escape" if ui.model().detail.is_some() => back(ui, w, cx),
        "escape" if !ui.model().search.read(cx).value().is_empty() => {
            ui.model()
                .search
                .update(cx, |input, cx| input.set_value("", w, cx));
        }
        _ => return,
    }
    cx.stop_propagation();
}

fn render(ui: &mut View, w: &mut Window, cx: &mut Context<View>) -> Stateful<Div> {
    #[cfg(all(test, feature = "ui-tests"))]
    if let Some(probe) = cx.try_global::<layout_audit::Probe>().cloned() {
        return probe.render(ui, w, cx);
    }
    #[cfg(all(windows, feature = "ui-tests"))]
    if cx.has_global::<preferences::material_check::FlyoutProbe>() {
        return preferences::material_check::probe(ui, cx);
    }
    #[cfg(feature = "ui-tests")]
    if let Some(batch) = cx.try_global::<visual::CardBatch>().copied() {
        return batch.render(ui, w, cx);
    }
    #[cfg(feature = "ui-tests")]
    if cx.has_global::<visual::Mode>()
        && let Some(entry) = ui.model().detail
    {
        return visual::scene(ui, entry, w, cx);
    }
    if let Some(launch) = cx.try_global::<Launch>()
        && let Some(entry) = ui.model().detail
    {
        let decorate = launch.decorate;
        let child = w.with_id((entry.id, usize::from(locale::english())), |w| {
            (entry.render)(ui, w, cx)
        });
        return div()
            .id("exported-demo")
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .p_6()
            .child(decorate(child, ui.palette()));
    }
    let state = ui.model_mut();
    let chrome = state.preferences.profile.options.chrome;
    let route = transitions::Route {
        section: state.section,
        detail: state.detail.map(|entry| entry.id),
        list: state.list,
    };
    let frame = state.entrance.frame(
        route,
        state.preferences.profile.options.page_transitions,
        w,
        cx,
    );
    let main = match state.detail {
        _ if state.section == Section::Settings => preferences::render(ui, frame, w, cx),
        Some(entry) => detail(ui, entry, frame, w, cx),
        None => catalog(ui, frame, w, cx),
    };
    div()
        .id("gallery")
        .track_focus(&ui.model().focus)
        .on_key_down(cx.listener(shortcuts))
        .size_full()
        .child(
            WindowFrame::new("gallery-frame")
                .chrome(chrome)
                .title_bar(window_title(ui, cx).pl(NAV_EDGE))
                .title_bar_actions(theme_button(ui, cx))
                .when(!chrome.sidebar_collapsed, |f| f.sidebar(sidebar(ui, w, cx)))
                .content(main),
        )
}

fn page_search(ui: &View) -> Div {
    let state = ui.model();
    let search = if state.section == Section::Settings {
        ui::component::SearchField::new(&state.preferences.query).placeholder(tr("搜索设置"))
    } else {
        ui::component::SearchField::new(&state.search).placeholder(tr("搜索组件或图标名称"))
    };
    div().flex_1().min_w_0().flex().justify_center().child(
        div()
            .debug_selector(|| "page-search".into())
            .w_full()
            .max_w(theme::dimension("searchWidth"))
            .child(search.shortcut(ui::platform::shortcut("F"))),
    )
}

fn window_title(ui: &View, cx: &mut Context<View>) -> Div {
    use ui::component::{Button, Sizable as _};
    use ui::design::{glyph, typography};

    let chrome = ui.model().preferences.profile.options.chrome;
    let label = if chrome.sidebar_collapsed {
        tr("展开侧栏")
    } else {
        tr("收起侧栏")
    };
    div()
        .h(chrome.height())
        .when(
            chrome.sidebar_style() == ui::component::WindowSidebar::Floating,
            |d| d.ml(chrome.margin()),
        )
        .flex_shrink_0()
        .flex()
        .items_center()
        .whitespace_nowrap()
        .child(
            div()
                .w(glyph::DEFAULT + NAV_ITEM_PAD * 2.)
                .mr(NAV_LABEL_GAP - NAV_ITEM_PAD)
                .flex_shrink_0()
                .flex()
                .justify_center()
                .child(
                    div().occlude().child(
                        Button::new("toggle-sidebar")
                            .variant(Tone::Ghost)
                            .with_size(chrome.control_height())
                            .icon("NavSideIcon")
                            .icon_size(glyph::DEFAULT)
                            .accessibility_label(label)
                            .tooltip(label)
                            .on_click(
                                cx.listener(|ui, _, w, cx| preferences::toggle_sidebar(ui, w, cx)),
                            ),
                    ),
                ),
        )
        .child(
            div()
                .debug_selector(|| "gallery-window-title".into())
                .min_w_0()
                .truncate()
                .text_size(typography::body())
                .font_weight(FontWeight::SEMIBOLD)
                .child("ElegantUI Gallery"),
        )
        .child(
            div()
                .debug_selector(|| "title-version".into())
                .ml_2()
                .flex_shrink_0()
                .text_size(typography::detail())
                .text_color(ui.palette().muted)
                .child(format!("v{}", ui::VERSION)),
        )
}

fn theme_button(ui: &View, cx: &mut Context<View>) -> Div {
    use ui::component::{Button, Sizable as _};
    let chrome = ui.model().preferences.profile.options.chrome;
    let (icon, label) = if ui.palette().dark {
        ("ThemeIcon", tr("切换到浅色模式"))
    } else {
        ("MoonIcon", tr("切换到深色模式"))
    };
    div()
        .w(ui::design::title_bar::BUTTON_WIDTH)
        .flex()
        .justify_center()
        .child(
            Button::new("theme")
                .variant(Tone::Ghost)
                .with_size(chrome.control_height())
                .icon(icon)
                .icon_size(ui::design::glyph::DEFAULT)
                .accessibility_label(label)
                .tooltip(label)
                .on_click(cx.listener(|ui, _, w, cx| preferences::toggle_theme(ui, w, cx))),
        )
}

// Only move the list on activation. A partially visible row should become
// fully visible, but browsing away from the selected row must remain possible.
fn reveal_navigation_row(scroll: &ScrollHandle, top: Pixels) {
    let Some(column) = scroll.bounds_for_item(0) else {
        return;
    };
    let viewport = scroll.bounds();
    let mut offset = scroll.offset();
    let top = column.top() + top + offset.y;
    let bottom = top + ui::design::navigation::ROW;
    if top < viewport.top() {
        offset.y += viewport.top() - top;
    } else if bottom > viewport.bottom() {
        offset.y -= bottom - viewport.bottom();
    } else {
        return;
    }
    scroll.set_offset(offset);
}

fn navigation_button(id: impl Into<ElementId>, p: Palette) -> Button {
    Button::new(id)
        .w_full()
        .h(ui::design::navigation::ROW)
        .relative()
        .rounded(ui::design::radius::control())
        .px(NAV_ITEM_PAD)
        .gap(NAV_LABEL_GAP)
        .justify_start()
        .text_size(ui::design::typography::label())
        .focus_visible(move |s| s.shadow(ui::design::elevation::keyboard_outline(p)))
}

// Only the scrolling links are cached. The FPS readout, title bar and live
// preview must keep rendering independently. GPUI invalidates the cached view
// for pointer input, layout, focus, and the navigation marker's own animation.
#[derive(PartialEq)]
struct NavigationInputs {
    english: bool,
    section: Section,
    favorites: usize,
    scroll: Pixels,
    leading: Pixels,
    scale: f32,
    style: theme::ThemeStyle,
    font_epoch: u32,
    colors: [Hsla; 6],
    rtl: bool,
    reduced: bool,
}

impl NavigationInputs {
    fn read(ui: &View, w: &Window, cx: &App) -> Self {
        let state = ui.model();
        let chrome = state.preferences.profile.options.chrome;
        let p = ui.palette();
        Self {
            english: locale::english(),
            section: state.section,
            favorites: state.favorites.len(),
            scroll: state.navigation_scroll.offset().y,
            leading: PAGE_INSET_Y
                + if chrome.sidebar_style() == ui::component::WindowSidebar::Inline {
                    chrome.top_margin()
                } else {
                    px(0.)
                },
            scale: w.scale_factor(),
            style: theme::ThemeStyle::current(),
            font_epoch: theme::font_epoch(),
            colors: [p.ink, p.muted, p.accent, p.hover, p.hover_strong, p.press],
            rtl: gpui_kit::base::LayoutDirection::global(cx).is_rtl(),
            reduced: cx.reduce_motion(),
        }
    }
}

struct Navigation {
    owner: WeakEntity<View>,
    rendered: Option<NavigationInputs>,
}

impl Render for Navigation {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.owner
            .update(cx, |ui, cx| {
                let inputs = NavigationInputs::read(ui, w, cx);
                let links = navigation_links(ui, inputs.leading, w, cx);
                self.rendered = Some(inputs);
                links.into_any_element()
            })
            .unwrap_or_else(|_| div().into_any_element())
    }
}

fn sidebar(ui: &View, w: &mut Window, cx: &mut Context<View>) -> Div {
    let owner = cx.weak_entity();
    let links = w.use_keyed_state("gallery-link-list", cx, |_, _| Navigation {
        owner,
        rendered: None,
    });
    let inputs = NavigationInputs::read(ui, w, cx);
    let content = if links
        .read(cx)
        .rendered
        .as_ref()
        .is_some_and(|old| *old != inputs)
    {
        // Render changed parent inputs in this frame, even before a deferred notification.
        links.into_any_element()
    } else {
        links
            .cached(StyleRefinement::default().size_full())
            .into_any_element()
    };
    div()
        .w(metrics::extent(SIDE))
        .flex_shrink_0()
        .flex()
        .flex_col()
        .px(NAV_EDGE)
        .child(div().flex_1().min_h_0().mb(NAV_EDGE).child(content))
        .child(sidebar_footer(ui, cx))
}

fn navigation_links(
    ui: &View,
    leading: Pixels,
    w: &mut Window,
    cx: &mut Context<View>,
) -> Stateful<Div> {
    let p = ui.palette();
    let state = ui.model();
    // Keep the marker in the same scrolling column as the entries. Measure
    // the heading and gaps instead of assuming a particular font or DPI.
    let stops = w.use_keyed_state("gallery-nav-stops", cx, |_, _| Vec::<Pixels>::new());
    let target = stops.read(cx).get(state.section.slot()).copied();
    let mark = target.map(|y| {
        elegant_ui::motion::transition(
            "gallery-nav-mark",
            y,
            elegant_ui::design::timing::NAVIGATION,
            w,
            cx,
        )
    });
    #[cfg(feature = "ui-tests")]
    ui::motion::trace::mark("navigation-build");
    let link = |section: Section| {
        let active = state.section == section;
        let label = if section == Section::All {
            tr("全部组件")
        } else {
            section.title()
        };
        let count = match section {
            Section::All => ENTRIES.len(),
            Section::Favorites => state.favorites.len(),
            Section::Group(category) => category.count(),
            Section::Icons => ui::assets::NAMES.len(),
            Section::Settings => 0,
        };
        let color = if active { p.ink } else { p.muted };
        let row_top = stops.read(cx).get(section.slot()).copied();
        let nav_icon: SharedString = format!("gallery-nav-{}", section.slot()).into();
        navigation_button(("gallery-section", section.slot()), p)
            .when(section == Section::All, |b| {
                b.debug_selector(|| "gallery-nav-all".into())
            })
            .when(section == Section::Group(Category::Monitors), |b| {
                b.debug_selector(|| "gallery-nav-monitors".into())
            })
            .text_color(color)
            .accessibility_label(label)
            .selected(active)
            .when(active, |b| {
                b.when(mark.is_none(), |b| {
                    b.bg(p.hover_strong)
                        .child(widgets::selection_mark(p.accent))
                })
            })
            .when(!active, |b| {
                b.hover(move |s| s.bg(p.hover).text_color(p.ink))
                    .active(move |s| s.bg(p.press))
            })
            .child(ui.moving_icon(
                &nav_icon,
                section.glyph(),
                Some(color),
                Some(ui::design::glyph::DEFAULT),
            ))
            .child(ui.icon_probe(&nav_icon))
            .child(label)
            .child(div().flex_1())
            .child(
                div()
                    .text_color(if active { color } else { p.muted })
                    .text_size(ui::design::typography::caption())
                    .child(count.to_string()),
            )
            .on_click(cx.listener(move |ui, _, w, cx| {
                if let Some(top) = row_top {
                    reveal_navigation_row(&ui.model().navigation_scroll, top);
                }
                switch_section(ui, section, w, cx);
            }))
    };
    navigation_list(
        link,
        mark,
        stops.clone(),
        p,
        leading,
        &state.navigation_scroll,
    )
}

fn navigation_list(
    link: impl Fn(Section) -> Button,
    mark: Option<Pixels>,
    stops: Entity<Vec<Pixels>>,
    p: Palette,
    leading: Pixels,
    scroll: &ScrollHandle,
) -> Stateful<Div> {
    div()
        .id("sidebar-links")
        .debug_selector(|| "gallery-navigation".into())
        .size_full()
        // GPUI counts viewport padding toward the scroll range, but excludes
        // the outer margins of its single content child.
        .pt(leading)
        .track_scroll(scroll)
        .overflow_y_scroll()
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap_1()
                .on_children_prepainted(move |bounds, w, cx| {
                    // The first child is the floating selection background.
                    let Some(first) = bounds.get(1) else { return };
                    let tops = bounds
                        .iter()
                        .skip(1)
                        .take(Category::ALL.len() + 4)
                        .map(|b| b.top() - first.top());
                    if !stops.read(cx).iter().copied().eq(tops.clone()) {
                        let ys = tops.collect();
                        let stops = stops.clone();
                        w.defer(cx, move |_, cx| {
                            stops.update(cx, |values, cx| {
                                *values = ys;
                                cx.notify();
                            })
                        });
                    }
                })
                .child(
                    div()
                        .debug_selector(|| "gallery-nav-selection".into())
                        .absolute()
                        .left_0()
                        .right_0()
                        .h(ui::design::navigation::ROW)
                        .rounded(ui::design::radius::control())
                        .when_some(mark, |d, y| d.top(y).bg(p.hover_strong)),
                )
                .child(link(Section::All))
                .child(link(Section::Favorites))
                .child(link(Section::Icons))
                .child(
                    div()
                        .mt(ui::design::space::CONTROL)
                        .mb_1()
                        .mx(NAV_ITEM_PAD)
                        .text_size(ui::design::typography::caption())
                        .text_color(p.muted)
                        .child(tr("组件分类")),
                )
                // Build one button at a time to avoid a large array on the Windows UI stack.
                .children(
                    Category::ALL
                        .into_iter()
                        .map(|category| link(Section::Group(category))),
                )
                .when_some(mark, |d, y| {
                    d.child(
                        div()
                            .debug_selector(|| "nav-mark".into())
                            .absolute()
                            .left_0()
                            .top(
                                y + (ui::design::navigation::ROW
                                    - ui::design::navigation::MARK_HEIGHT)
                                    / 2.,
                            )
                            .w(ui::design::navigation::MARK_WIDTH)
                            .h(ui::design::navigation::MARK_HEIGHT)
                            .rounded_full()
                            .bg(p.accent),
                    )
                }),
        )
}

fn sidebar_footer(ui: &View, cx: &mut Context<View>) -> Div {
    let state = ui.model();
    let p = ui.palette();
    let settings_icon: SharedString = "settings-nav".into();
    div()
        .flex()
        .flex_col()
        .py(NAV_EDGE)
        .gap_2()
        .border_t_1()
        .border_color(p.stroke)
        .child(
            navigation_button("gallery-preferences", p)
                .debug_selector(|| "gallery-preferences".into())
                .accessibility_label(tr("设置"))
                .selected(state.section == Section::Settings)
                .when_else(
                    state.section == Section::Settings,
                    |b| {
                        b.bg(p.hover_strong)
                            .child(widgets::selection_mark(p.accent))
                    },
                    |b| {
                        b.hover(move |s| s.bg(p.hover))
                            .active(move |s| s.bg(p.press))
                    },
                )
                .child(ui.moving_icon(
                    &settings_icon,
                    "SettingsIcon",
                    Some(p.ink),
                    Some(ui::design::glyph::DEFAULT),
                ))
                .child(ui.icon_probe(&settings_icon))
                .child(tr("设置"))
                .child(div().flex_1())
                .child(
                    div()
                        .text_size(ui::design::typography::caption())
                        .text_color(p.muted)
                        .child(ui::platform::shortcut(",")),
                )
                .on_click(cx.listener(|ui, _, w, cx| preferences::toggle_page(ui, w, cx))),
        )
        .when(state.preferences.profile.options.fps, |d| {
            d.child(div().px(NAV_ITEM_PAD).child(state.fps.clone()))
        })
}

fn favorite(ui: &View, entry: &'static Entry, w: &mut Window, cx: &mut Context<View>) -> Button {
    let palette = ui.palette();
    let saved = ui.model().favorites.contains(entry.id);
    let label = if saved {
        tr("取消收藏")
    } else {
        tr("收藏组件")
    };
    Button::new(SharedString::from(format!("favorite-{}", entry.id)))
        .size(metrics::extent(32.))
        .flex_shrink_0()
        .rounded(ui::design::radius::selection())
        .selected(saved)
        .focus_visible(move |s| s.shadow(ui::design::elevation::keyboard_outline(palette)))
        .accessibility_label(format!("{}{}", label, entry.display_title()))
        .tooltip(move |w, cx| widgets::tooltip(label, w, cx))
        .child(ui::star::favorite_icon(
            (ElementId::from(entry.id), "favorite-burst"),
            saved,
            ui.model()
                .favorite_change
                .filter(|(id, _)| *id == entry.id)
                .map(|(_, at)| at),
            w,
            cx,
        ))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            let state = ui.model_mut();
            state.favorite_change =
                (!cx.reduce_motion()).then(|| (entry.id, std::time::Instant::now()));
            let favorites = &mut state.favorites;
            if !favorites.insert(entry.id) {
                favorites.remove(entry.id);
            }
            cx.notify();
        }))
}

fn catalog(ui: &View, frame: transitions::Frame, w: &mut Window, cx: &mut Context<View>) -> Div {
    let p = ui.palette();
    let state = ui.model();
    let query = ui::section_search::parse_query(&state.search.read(cx).value());
    let section = state.section;
    let entries: Vec<_> = ENTRIES
        .iter()
        .filter(|entry| section.includes(entry, &state.favorites) && entry.matches(&query))
        .collect();
    let is_icons = section == Section::Icons;
    let icons: Vec<_> = if is_icons {
        ui::assets::NAMES
            .iter()
            .map(|(name, _)| *name)
            .filter(|name| {
                query
                    .iter()
                    .all(|term| ui::search_fold::contains(name, term))
            })
            .collect()
    } else {
        Vec::new()
    };
    let controls = ui.segments(
        "layout",
        vec![
            (
                tr("网格").into(),
                Some("AppsIcon"),
                Rc::new(|ui, _, _| set_list(ui, false)),
                !state.list,
            ),
            (
                tr("列表").into(),
                Some("ListIcon"),
                Rc::new(|ui, _, _| set_list(ui, true)),
                state.list,
            ),
        ],
        cx,
    );
    let chrome = state.preferences.profile.options.chrome;
    let gutter = page_gutter(chrome);
    let header_height = page_header_height(chrome, w);
    let header = div()
        .flex()
        .items_center()
        .gap_3()
        .mx(gutter)
        .h(header_height)
        .flex_shrink_0()
        .child(heading(section.title()))
        .child(page_search(ui))
        .child(controls);
    let body = if entries.is_empty() && icons.is_empty() {
        empty(ui, !query.is_empty(), cx)
    } else {
        let content = page_size(chrome, w);
        let available = f32::from(content.width - gutter * 2.);
        let mut view = div()
            .flex()
            .flex_col()
            .gap(px(if state.list { LIST_GAP } else { GAP }))
            .pb(gutter)
            .px(gutter);
        // Preserve the entire scroll extent. Input state lives in Gallery.
        let offset = f32::from(-state.catalog_scroll.offset().y);
        let viewport = f32::from(content.height - header_height).max(0.);
        // Collapse each run of unmounted rows into a single spacer.
        // Gaps within that run count toward its height as well.
        let gap = if state.list { LIST_GAP } else { GAP };
        let mut skipped = 0.;
        let mut top = 0.;
        let mut visible = |height: f32| {
            // Mount only intersecting rows. A hidden chart can otherwise start a
            // native animation and invalidate the whole window for a second.
            let intersects = top + height > offset && top < offset + viewport;
            top += height + if state.list { LIST_GAP } else { GAP };
            intersects
        };
        if is_icons {
            let columns = if state.list {
                1
            } else {
                columns(available, 140.)
            };
            for row in icons.chunks(columns) {
                let height = if state.list { 48. } else { 95. };
                if !visible(height) {
                    skipped += height + gap;
                    continue;
                }
                if skipped > 0. {
                    view = view.child(div().flex_shrink_0().h(px(skipped - gap)));
                    skipped = 0.;
                }
                view = view.child(grid_row(
                    columns,
                    row.iter().map(|name| icon_sample(ui, name, cx)),
                ));
            }
        } else {
            let columns = if state.list {
                1
            } else {
                columns(available, f32::from(metrics::extent(MIN_CARD)))
            };
            for row in entries.chunks(columns) {
                let height = 2. * BORDER
                    + if state.list {
                        list_height(row[0].category)
                    } else {
                        f32::from(metrics::extent(PREVIEW_HEIGHT) + metrics::extent(FOOTER_HEIGHT))
                    };
                if !visible(height) {
                    skipped += height + gap;
                    continue;
                }
                if skipped > 0. {
                    view = view.child(div().flex_shrink_0().h(px(skipped - gap)));
                    skipped = 0.;
                }
                view = view.child(grid_row(
                    columns,
                    row.iter().map(|entry| card(ui, entry, w, cx)),
                ));
            }
        }
        if skipped > 0. {
            view = view.child(div().flex_shrink_0().h(px(skipped - gap)));
        }
        view
    };
    frame.page(header, scroll("catalog", &state.catalog_scroll, p, body))
}

fn heading(title: impl Into<SharedString>) -> Div {
    div()
        .h(px(32.))
        .flex()
        .items_center()
        .text_size(ui::design::typography::title())
        .font_family(theme::display_font())
        .font_weight(FontWeight::SEMIBOLD)
        .child(title.into())
}

fn scroll(id: &'static str, handle: &ScrollHandle, p: Palette, body: Div) -> Div {
    div()
        .flex_1()
        .min_h_0()
        .relative()
        .child(
            div()
                .id(id)
                .debug_selector(move || format!("gallery-scroll-{id}"))
                .size_full()
                .track_scroll(handle)
                .overflow_y_scroll()
                .child(ui::renderer::scroll_body(id, handle, body)),
        )
        .child(
            scrollbar::scrollbar("gallery-scroll", handle, p.dark)
                .border(2.)
                .track_only(),
        )
}

fn set_list(ui: &mut View, list: bool) {
    let state = ui.model_mut();
    state.hovered = None;
    state.list = list;
    state.catalog_scroll.set_offset(Point::default());
}

fn columns(width: f32, minimum: f32) -> usize {
    (((width + GAP) / (minimum + GAP)).floor() as usize).max(1)
}

fn grid_row(columns: usize, items: impl ExactSizeIterator<Item = impl IntoElement>) -> Div {
    let missing = columns - items.len();
    div()
        .flex()
        .flex_shrink_0()
        .gap(px(GAP))
        .children(items)
        // Empty slots use the same border box as a card, keeping the last row aligned.
        .children((0..missing).map(|_| {
            div()
                .flex_1()
                .min_w_0()
                .border_1()
                .border_color(transparent_black())
        }))
}

fn empty(ui: &View, filtered: bool, cx: &Context<View>) -> Div {
    let p = ui.palette();
    let msg = if filtered {
        tr("没有匹配的结果")
    } else {
        tr("还没有收藏组件")
    };
    let action = if filtered {
        tr("清空搜索")
    } else {
        tr("浏览全部组件")
    };
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_3()
        .pt(px(110.))
        .child(icon(if filtered { "SearchIcon" } else { "StarIcon" }, p.muted).size(px(34.)))
        .child(layout_title(p, msg))
        .child(
            ui.btn("empty", action, None, Tone::Plain)
                .on_click(cx.listener(move |ui, _, w, cx| {
                    let target = if filtered {
                        ui.model().section
                    } else {
                        Section::All
                    };
                    switch_section(ui, target, w, cx);
                })),
        )
}

fn layout_title(p: Palette, text: impl Into<SharedString>) -> Div {
    div()
        .font_weight(theme::LABEL_WEIGHT)
        .text_size(ui::design::typography::subtitle())
        .text_color(p.ink)
        .child(text.into())
}

fn surface(p: Palette) -> Div {
    div()
        .border_1()
        .border_color(p.stroke)
        .rounded(ui::design::radius::surface())
        .bg(p.layer)
}

fn preview(ui: &View, entry: &Entry, w: &mut Window, cx: &mut Context<View>) -> Stateful<Div> {
    let expanded = ui.model().detail.is_some();
    let preview = div();
    #[cfg(all(test, feature = "ui-tests"))]
    let preview = preview.when_some(cx.try_global::<layout_audit::Probe>(), |d, probe| {
        let child = probe.child.clone();
        d.debug_selector(|| "preview-frame".into())
            .on_children_prepainted(move |children, _, _| child.set(children.first().copied()))
    });
    let preview = preview
        .id(entry.id)
        .flex()
        .items_center()
        .justify_center()
        .px(card_inset())
        .h(metrics::extent(if expanded {
            metrics::DETAIL_PREVIEW
        } else {
            PREVIEW_HEIGHT
        }))
        .when(expanded, |d| {
            d.debug_selector(|| "gallery-detail-preview".into())
        })
        .child(w.with_id((entry.id, usize::from(locale::english())), |w| {
            (entry.render)(ui, w, cx)
        }));
    #[cfg(feature = "ui-tests")]
    let preview = motion_tour::measure(preview, entry.id, cx);
    preview
}

fn card_inset() -> Pixels {
    ui::design::space::scaled(ui::design::space::SECTION)
}

fn card(ui: &View, entry: &'static Entry, w: &mut Window, cx: &mut Context<View>) -> Stateful<Div> {
    use ui::design::{glyph, space};
    let p = ui.palette();
    let list = ui.model().list;
    // The hit areas share one inset on all sides. Their contents line up
    // with the preview, independently of the width of the card.
    let edge = space::scaled(space::COMPACT);
    let padding = card_inset() - edge;
    let favorite_width = glyph::DEFAULT + padding * 2.;
    let source: SharedString = format!("source-{}", entry.id).into();
    let label = Button::new(source.clone())
        .relative()
        .flex_1()
        .min_w_0()
        .h_full()
        .justify_start()
        .gap_2()
        .px(padding)
        .focus_visible(move |s| s.shadow(ui::design::elevation::keyboard_outline(p)))
        .accessibility_label(format!(
            "{} · {}",
            tr("查看组件与源码"),
            entry.display_title()
        ))
        .tooltip(|w, cx| widgets::tooltip(tr("查看组件与源码"), w, cx))
        .rounded(ui::design::radius::selection())
        // The longest API names need an independent line at minimum card width.
        // Reserve both action targets even at large text sizes.
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .truncate()
                        .font_weight(theme::LABEL_WEIGHT)
                        .text_color(p.ink)
                        .text_size(ui::design::typography::label())
                        .line_height(ui::design::typography::label() + ui::design::space::ICON_TEXT)
                        .child(entry.display_title()),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(ui::design::typography::caption())
                        .text_color(p.muted)
                        .line_height(ui::design::typography::caption() + ui::design::space::COMPACT)
                        .child(if entry.title_repeats_api() {
                            entry.category.label()
                        } else {
                            entry.api
                        }),
                ),
        )
        .child(div().flex_shrink_0().child(ui.moving_icon(
            &source,
            "MonoFontIcon",
            Some(p.muted),
            Some(ui::design::glyph::DEFAULT),
        )))
        .child(ui.icon_probe(&source))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, w, cx| open(ui, entry, w, cx)));
    let favorite = favorite(ui, entry, w, cx).w(favorite_width).h_full();
    #[cfg(all(test, feature = "ui-tests"))]
    let (label, favorite) = if cx.has_global::<layout_audit::Probe>() {
        (
            label.debug_selector(|| "caption-source".into()),
            favorite.debug_selector(|| "caption-favorite".into()),
        )
    } else {
        (label, favorite)
    };
    let material = theme::has_material(w, cx);
    let description = div()
        .flex()
        .items_center()
        .p(edge)
        .gap(edge)
        .h(metrics::extent(FOOTER_HEIGHT))
        .when(!list, |d| {
            d.border_t_1()
                .border_color(p.stroke)
                .rounded_b(ui::design::radius::inner_surface())
        })
        .when(list, |d| d.w(px(LIST_LABEL)).min_w_0())
        .child(label)
        .child(favorite);
    #[cfg(all(test, feature = "ui-tests"))]
    let description = description
        .when(cx.has_global::<layout_audit::Probe>(), |d| {
            d.debug_selector(|| "caption-frame".into())
        })
        .on_children_prepainted(move |bounds, _, _| {
            let [source, star] = bounds.as_slice() else {
                panic!("missing actions on {}", entry.id)
            };
            assert!(
                source.right() < star.left()
                    && star.size.width >= px(32.)
                    && (source.center().y - star.center().y).abs() <= px(1.),
                "{} source={source:?} favorite={star:?}",
                entry.id
            );
        });
    let sample = preview(ui, entry, w, cx);
    let highlight = elegant_ui::motion::transition(
        (ElementId::from(entry.id), "card-hover"),
        f32::from(ui.model().hovered == Some(entry.id)),
        elegant_ui::design::timing::CONTROL,
        w,
        cx,
    );
    // A shadow paints through a translucent card. Raise the surface tint
    // on Mica and reserve the shadow for cards with an opaque base.
    let card = surface(p)
        .bg(if material {
            theme::mix(p.layer, p.layer_strong, highlight)
        } else {
            p.background.blend(p.layer)
        })
        .id(entry.id)
        .debug_selector(|| entry.id.to_owned())
        .min_w_0()
        .flex_1()
        .flex()
        .border_color(theme::mix(p.stroke, p.accent, 0.38 * highlight))
        .when(
            !material && highlight > 0. && !theme::ThemeStyle::current().high_contrast,
            |d| d.shadow(ui::design::elevation::card(p.dark, highlight)),
        )
        .on_hover(cx.listener(move |ui, over: &bool, _, cx| {
            let card = &mut ui.model_mut().hovered;
            if *over {
                *card = Some(entry.id);
            } else if *card == Some(entry.id) {
                *card = None;
            } else {
                return;
            }
            cx.notify();
        }));
    if list {
        // At the minimum window width and large type, let the title column
        // yield space before the controls lose their horizontal gutters.
        // Match the grid preview's usable width for longer English labels.
        let min_sample = if locale::english() {
            metrics::extent(MIN_CARD) - px(2. * BORDER)
        } else {
            metrics::extent(192.) + card_inset() * 2.
        };
        card.items_center().child(description).child(
            sample
                .flex_1()
                .min_w(min_sample)
                .h(px(list_height(entry.category)))
                .rounded(ui::design::radius::inner_surface()),
        )
    } else {
        card.flex_col().child(sample).child(description)
    }
}

fn icon_sample(ui: &View, name: &'static str, cx: &Context<View>) -> Button {
    let p = ui.palette();
    let key: SharedString = format!("symbol-{name}").into();
    Button::new(key.clone())
        .relative()
        .flex_1()
        .min_w_0()
        .gap_2()
        .rounded(ui::design::radius::surface())
        .border_1()
        .border_color(p.stroke)
        .bg(p.layer_strong)
        .when_else(
            ui.model().list,
            |b| b.h(px(48.)).justify_start().px(card_inset()),
            |b| b.flex_col().h(px(95.)),
        )
        .hover(move |s| {
            s.bg(p.accent.opacity(0.08))
                .border_color(p.accent.opacity(0.35))
        })
        .active(move |s| s.bg(p.accent.opacity(0.16)).border_color(p.accent))
        .debug_selector(move || name.into())
        .accessibility_label(format!("{} {name}", tr("复制代码")))
        .tooltip(move |w, cx| widgets::tooltip(format!("{} {name}", tr("复制代码")), w, cx))
        .child(ui.moving_icon(&key, name, Some(p.ink), Some(px(22.))))
        .child(
            div()
                .text_color(p.muted)
                .text_size(ui::design::typography::caption())
                .child(name.trim_end_matches("Icon")),
        )
        .child(ui.icon_probe(&key))
        .with_feedback()
        .on_click(cx.listener(move |ui, _, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(name.to_owned()));
            ui.notify_toast(ToastKind::Success, format!("{} {name}", tr("已复制")));
            cx.notify();
        }))
}

// Keep the static Rust example independent of the animated preview. The
// inspector uses its own read-only code view with a different lifetime.
struct Source {
    code: &'static str,
    lines: usize,
    batch: usize,
    started: std::time::Instant,
}
impl Source {
    const LEADING: f32 = 1.65;

    fn show(
        entry: &'static Entry,
        animated: bool,
        w: &mut Window,
        cx: &mut Context<View>,
    ) -> (SharedString, AnyElement) {
        let source = w.use_keyed_state((ElementId::from(entry.id), "demo-source"), cx, |w, cx| {
            let code = entry.source();
            let lines = code.lines().count();
            let budget = ui::motion::FrameRate::current(cx).interval(w.refresh_interval(cx));
            // A cold font can consume a 10 ms frame by itself. Slow presets
            // should not wait through several low-frequency callbacks.
            let split =
                animated && !cx.reduce_motion() && budget <= std::time::Duration::from_millis(10);
            Self {
                code,
                lines,
                batch: if split { 0 } else { lines },
                started: cx.background_executor().now(),
            }
        });
        let text = source.read(cx);
        let code = SharedString::from(text.code);
        let height = (ui::design::typography::body() * Self::LEADING * text.lines as f32).ceil()
            + w.rem_size() * 2.;
        let content = source.cached(
            StyleRefinement::default()
                .w_full()
                .h(height)
                .flex_shrink_0(),
        );
        (code, content.into_any_element())
    }
}
impl Render for Source {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // On high refresh displays the first frame lays out the controls.
        // Populate the code panel during entry, with a wall-clock deadline
        // even if a presentation is late. Copy and scroll use the full source.
        let mut text = self.code;
        if self.batch < self.lines {
            let elapsed = cx
                .background_executor()
                .now()
                .saturating_duration_since(self.started);
            if !cx.reduce_motion() && elapsed < ui::design::timing::FAST / 2 {
                let end = self
                    .code
                    .split_inclusive('\n')
                    .take(self.batch)
                    .map(str::len)
                    .sum::<usize>();
                text = self.code[..end].trim_end_matches('\n');
                self.batch = (2 * self.batch + 1).min(self.lines);
                ui::motion::request_frame(w, cx);
            } else {
                self.batch = self.lines;
            }
        }
        #[cfg(feature = "ui-tests")]
        if text.len() == self.code.len() {
            ui::motion::trace::mark("source-ready");
        }
        div()
            .id("rust")
            .when(text.len() == self.code.len(), |d| {
                d.debug_selector(|| "gallery-source-ready".into())
            })
            .size_full()
            .overflow_x_scroll()
            .p_4()
            .font_family(theme::mono_font())
            .text_size(ui::design::typography::body())
            .line_height(relative(Self::LEADING))
            .whitespace_nowrap()
            .child(text)
    }
}

fn detail(
    ui: &View,
    entry: &'static Entry,
    frame: transitions::Frame,
    w: &mut Window,
    cx: &mut Context<View>,
) -> Div {
    let p = ui.palette();
    let options = &ui.model().preferences.profile.options;
    let gutter = page_gutter(options.chrome);
    let lab = ui.model().inspector.as_deref();
    let (copy, source) = if let Some(lab) = lab {
        let code = lab.code();
        let view = inspector::source_view(entry.id, code.clone(), lab.language(), w, cx);
        (code, view)
    } else {
        Source::show(
            entry,
            ui.model().preferences.profile.options.page_transitions,
            w,
            cx,
        )
    };
    let bar = div()
        .flex()
        .items_center()
        .gap_2()
        .h(page_header_height(options.chrome, w))
        .mx(gutter)
        .flex_shrink_0()
        .child(
            ui.btn(
                "back",
                ui.model().section.title(),
                Some("ArrowLeftIcon"),
                Tone::Ghost,
            )
            .on_click(cx.listener(|ui, _, w, cx| back(ui, w, cx))),
        )
        .child(icon("ChevronRight", p.faint))
        .child(
            div()
                .min_w_0()
                .max_w(metrics::extent(150.))
                .truncate()
                .child(entry.display_title()),
        )
        .child(page_search(ui))
        .child(
            ui.btn(
                "inspect",
                if lab.is_some() {
                    tr("返回原示例")
                } else {
                    tr("配置组件")
                },
                Some("SettingsIcon"),
                if lab.is_some() {
                    Tone::Accent
                } else {
                    Tone::Plain
                },
            )
            .on_click(cx.listener(move |ui, _, w, cx| inspector::toggle(ui, entry, w, cx))),
        );
    let title = div()
        .flex()
        .items_center()
        .gap_3()
        .child(heading(entry.display_title()))
        .when(!entry.title_repeats_api(), |d| {
            d.child(
                div()
                    .text_color(p.muted)
                    .text_size(ui::design::typography::subheading())
                    .child(entry.api),
            )
        })
        .child(div().flex_1())
        .child(favorite(ui, entry, w, cx).debug_selector(|| "detail-favorite".into()));
    let content = div()
        .px(gutter)
        .pb_6()
        .flex()
        .flex_col()
        .gap_4()
        .child(
            // Reserve the burst's overhang inside the scroll clip. Split the
            // existing 16 px title gap so the preview stays at the same height.
            div()
                .flex()
                .flex_col()
                .pt(ui::design::space::CONTROL)
                .gap(ui::design::space::COMPACT)
                .child(title)
                .child(div().text_color(p.muted).child(entry.display_description())),
        )
        .child(match lab {
            Some(lab) => lab.render(ui, w, cx).into_any_element(),
            None => surface(p)
                .child(preview(ui, entry, w, cx).rounded(ui::design::radius::surface()))
                .into_any_element(),
        });
    let code = surface(p)
        .debug_selector(|| "gallery-code-panel".into())
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .h(px(50.))
                .px_4()
                .border_b_1()
                .border_color(p.stroke)
                .child(match lab {
                    Some(lab) => lab.output_picker(ui, cx),
                    None => layout_title(p, tr("Rust 示例")).into_any_element(),
                })
                .child(
                    ui.btn(
                        "copy",
                        if lab.is_some_and(|l| l.language() == "toml") {
                            tr("复制依赖")
                        } else {
                            tr("复制代码")
                        },
                        Some("CopyIcon"),
                        Tone::Plain,
                    )
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(copy.to_string()));
                        ui.notify_toast(ToastKind::Success, tr("已复制"));
                        cx.notify();
                    })),
                ),
        )
        .child(source);
    // Keep the same minimum usable preview width as a single-column page.
    let min_preview = metrics::extent(MIN_WINDOW_WIDTH - SIDE - 2. * GUTTER) + gutter * 2.;
    let min_code = metrics::extent(320.);
    let width = page_size(options.chrome, w).width;
    if options.split_details && width >= min_preview + min_code {
        use ui::component::{Resizable, resizable_panel};
        let preview = scroll("details", &ui.model().detail_scroll, p, content);
        let source = scroll(
            "details-source",
            &ui.model().source_scroll,
            p,
            div().px(gutter).pb_6().child(code),
        );
        let pane =
            |id: &'static str, child: Div| div().id(id).size_full().flex().flex_col().child(child);
        let split = Resizable::new("gallery-detail-split")
            .child(
                resizable_panel()
                    .size(min_preview)
                    .size_range(min_preview..width)
                    .child(pane("detail-preview-pane", preview)),
            )
            .child(
                resizable_panel()
                    .size_range(min_code..width)
                    .child(pane("detail-source-pane", source)),
            );
        return frame.page(bar, div().min_h_0().flex_1().child(split));
    }
    frame.page(
        bar,
        scroll("details", &ui.model().detail_scroll, p, content.child(code)),
    )
}

#[cfg(all(test, feature = "ui-tests"))]
#[path = "gallery/layout_audit.rs"]
mod layout_audit;

#[cfg(test)]
mod tests {
    use super::{Category, ENTRIES, GAP, MIN_CARD, Section, columns};
    use std::collections::HashSet;

    #[test]
    fn gallery_index_matches_the_live_registry() {
        for (english, name) in [(false, "GALLERY.md"), (true, "GALLERY.en.md")] {
            let index = super::locale::scoped(english, super::index_markdown);
            let rows = index.lines().filter(|line| line.starts_with("| ["));
            assert_eq!(rows.count(), ENTRIES.len());

            // The SDK can regenerate both indexes without the repository docs.
            // tools/reference.py requires these files in a source checkout.
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
            if path.try_exists().unwrap() {
                let saved = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
                assert_eq!(index.trim(), saved.trim(), "Regenerate {name} from Gallery");
            }
        }
    }

    #[test]
    fn each_standalone_control_has_its_own_preview() {
        let api = [
            ("button", "Button"),
            ("button_group", "ButtonGroup"),
            ("toggle_button", "Toggle"),
            ("toggle_group", "ToggleGroup"),
            ("input_group", "InputGroup"),
            ("otp_input", "OtpInput"),
            ("progress_circle", "ProgressCircle"),
            ("vertical_slider", "Slider"),
            ("tree_select", "TreeSelect"),
            ("cascader", "Cascader"),
            ("transfer_list", "TransferList"),
            ("property_grid", "PropertyGrid"),
            ("data_grid", "DataGrid"),
            ("date_time_picker", "DateTimePicker"),
            ("masked_input", "MaskedInput"),
            ("file_drop_zone", "FileDropZone"),
            ("number_input", "NumberInput"),
            ("auto_complete", "AutoComplete"),
            ("tour", "Tour"),
            ("event_timeline", "Timeline"),
            ("dock", "Dock"),
            ("editor", "Editor"),
            ("diff", "Diff"),
            ("command", "Command"),
            ("grid_layout", "GridLayout"),
            ("text_view", "TextView"),
            ("chart", "Chart"),
            ("carousel", "Carousel"),
            ("accordion", "Accordion"),
            ("avatar", "Avatar"),
            ("pagination", "Pagination"),
            ("dropdown_button", "DropdownButton"),
            ("time_field", "TimeField"),
            ("empty_state", "Empty"),
            ("skeleton", "Skeleton"),
            ("side_menu", "Sidebar"),
            ("resizable", "Resizable"),
            ("tree_view", "Tree"),
            ("list_view", "List"),
            ("virtual_list", "VirtualList"),
            ("checkbox", "Checkbox"),
            ("radio", "Radio"),
            ("slider", "Slider"),
            ("combobox", "Combobox"),
            ("textarea", "Textarea"),
            ("form", "Form"),
            ("label", "Label"),
            ("badge", "Badge"),
            ("alert", "Alert"),
            ("progress", "Progress"),
            ("popover", "Popover"),
            ("tag", "Tag"),
            ("switch", "Switch"),
            ("segments", "Segments"),
            ("input", "TextField"),
            ("search_field", "SearchField"),
            ("date", "DatePicker"),
            ("date_range", "DatePicker"),
            ("color", "ColorPicker"),
            ("select", "Select"),
            ("setting", "SettingCard"),
            ("pill", "StatusPill"),
            ("loading", "Spinner"),
            ("keycaps", "Keycaps"),
            ("toast", "Toast"),
            ("window_dialog", "Dialog"),
            ("menu", "Menu"),
            ("dense", "TimePlot"),
            ("large_grid", "Grid"),
            ("table", "MetricTable"),
        ];
        for (name, kind) in api {
            let entry = ENTRIES.iter().find(|entry| entry.id == name).expect(name);
            let source = entry.source();
            // The rich-text demo switches between both static document constructors.
            // The entity-backed TextView::new path is exercised in tests/advanced.rs.
            let shown = match kind {
                "TextView" => {
                    source.contains("TextView::markdown(") && source.contains("TextView::html(")
                }
                _ => source.contains(&format!("{kind}::new(")),
            };
            assert!(shown, "missing {kind} in {name}");
        }
    }

    #[test]
    fn every_demo_has_a_unique_id_and_a_complete_source_example() {
        let mut ids = HashSet::new();
        for entry in ENTRIES {
            assert!(ids.insert(entry.id), "duplicate entry {}", entry.id);
            let source = entry.source();
            assert!(
                source.starts_with(&format!("fn {}(", entry.id)),
                "{}",
                entry.id
            );
            for glyph in source
                .split('"')
                .skip(1)
                .step_by(2)
                .filter(|s| s.ends_with("Icon"))
            {
                assert!(
                    elegant_ui::assets::NAMES
                        .iter()
                        .any(|(name, _)| *name == glyph),
                    "unregistered icon {glyph} in {}",
                    entry.id
                );
            }
            assert!(source.ends_with('}'));
            assert!(!source.contains("\nfn "));
        }
    }

    #[test]
    fn title_api_and_category_match_and_favorites_are_scoped() {
        let entry = ENTRIES.iter().find(|entry| entry.id == "switch").unwrap();
        assert!(entry.matches(&["开关".into(), "switch".into(), "表单".into()]));
        assert!(!entry.matches(&["开关".into(), "input".into()]));
        let saved = HashSet::from([entry.id]);
        assert!(Section::Group(Category::Form).includes(entry, &saved));
        assert_eq!(
            ENTRIES
                .iter()
                .filter(|e| Section::Favorites.includes(e, &saved))
                .count(),
            1
        );
        assert!(!Section::Icons.includes(entry, &saved));
    }

    #[test]
    fn the_minimum_window_fits_two_columns_and_the_default_fits_three() {
        for (width, expected) in [(820., 2), (1200., 3), (1500., 4)] {
            let chrome = elegant_ui::component::WindowChrome::default();
            let area = chrome.content_size(
                gpui_kit::size(gpui_kit::px(width), gpui_kit::px(560.)),
                gpui_kit::px(super::SIDE),
            );
            let available = f32::from(area.width - super::page_gutter(chrome) * 2.);
            assert_eq!(columns(available, MIN_CARD), expected);
            assert!(expected as f32 * MIN_CARD + (expected - 1) as f32 * GAP <= available);
        }
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn search_and_return_preserve_preview_state() {
        use gpui_kit::{AppContext, TestAppContext};
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut view = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let gallery = cx.new(|cx| super::gallery(w, cx));
            view = Some(gallery.clone());
            gpui_kit::base::Root::new(gallery, w, cx)
        });
        let view = view.unwrap();
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                ui.model_mut().period = "year".into();
                ui.model()
                    .search
                    .update(cx, |input, cx| input.set_value("segments", w, cx));
            });
        });
        cx.update(|w, cx| {
            let entry = ENTRIES.iter().find(|e| e.id == "segments").unwrap();
            view.update(cx, |ui, cx| super::open(ui, entry, w, cx));
            w.draw(cx).clear(cx);
        });
        cx.simulate_keystrokes("escape");
        cx.update(|_, cx| {
            let state = view.read(cx).model();
            assert!(state.detail.is_none());
            assert_eq!(state.period.as_ref(), "year");
            assert_eq!(state.search.read(cx).value().as_ref(), "segments");
        });
    }

    #[test]
    fn sidebar_counts_cover_each_registered_example_once() {
        let mut total = 0;
        for category in Category::ALL {
            let count = category.count();
            assert_eq!(
                count,
                ENTRIES.iter().filter(|e| e.category == category).count()
            );
            total += count;
        }
        assert_eq!(total, ENTRIES.len());
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn chart_mounts_only_when_its_row_reaches_the_viewport() {
        use gpui_kit::{AppContext, TestAppContext, point, px, size};
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        let mut gallery = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let view = cx.new(|cx| super::gallery(w, cx));
            gallery = Some(view.clone());
            gpui_kit::base::Root::new(view, w, cx)
        });
        let view = gallery.unwrap();
        cx.simulate_resize(size(px(1200.), px(808.)));
        let redraw = |cx: &mut gpui_kit::VisualTestContext, offset| {
            cx.update(|w, cx| {
                let scroll = view.read(cx).model().catalog_scroll.clone();
                scroll.set_offset(point(px(0.), -px(offset)));
                w.refresh();
                w.draw(cx).clear(cx);
                scroll.max_offset().y
            })
        };
        let extent = redraw(cx, 0.);
        assert!(cx.debug_bounds("text_view").is_some());
        assert!(cx.debug_bounds("chart").is_none());
        assert_eq!(redraw(cx, 204.), extent);
        assert!(cx.debug_bounds("chart").is_some());
        assert_eq!(redraw(cx, 0.), extent);
        assert!(cx.debug_bounds("chart").is_none());
        cx.simulate_resize(size(px(1200.), px(1024.)));
        redraw(cx, 0.);
        assert!(cx.debug_bounds("chart").is_some());
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn previews_do_not_expose_icon_asset_names_as_actions() {
        use gpui_kit::{AppContext, TestAppContext, base};
        let mut app = TestAppContext::single();
        app.update(|cx| {
            elegant_ui::init(cx);
            cx.set_reduce_motion(true);
            cx.set_global(super::visual::Mode::Check);
        });
        let mut view = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let gallery = cx.new(|cx| super::gallery(w, cx));
            view = Some(gallery.clone());
            base::Root::new(gallery, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_accessibility_activation();
        let mut issues = Vec::new();
        let mut actions = 0;
        for entry in ENTRIES {
            cx.update(|w, cx| {
                view.update(cx, |ui, cx| super::open(ui, entry, w, cx));
                w.draw(cx).clear(cx);
                let raw = w.debug_a11y_tree_json().expect("AccessKit frame");
                let tree: serde_json::Value = serde_json::from_str(&raw).unwrap();
                for node in tree["nodes"].as_object().unwrap().values() {
                    let a = &node["aria"];
                    let role = a["role"].as_str().unwrap_or_default();
                    if !matches!(
                        role,
                        "Button" | "Tab" | "Link" | "Switch" | "CheckBox" | "RadioButton"
                    ) {
                        continue;
                    }
                    actions += 1;
                    if let Some(label) = a["label"].as_str()
                        && (elegant_ui::assets::NAMES
                            .iter()
                            .any(|(name, _)| *name == label)
                            || label.trim().is_empty())
                    {
                        issues.push(format!("{} {role} {label:?}", entry.id));
                    }
                }
            });
        }
        assert!(actions > 0);
        assert!(issues.is_empty(), "{issues:?}");
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn every_preview_renders_in_both_themes_at_minimum_size() {
        use gpui_kit::{AppContext, TestAppContext, component::ThemeMode, px, size};
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut view = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let gallery = cx.new(|cx| super::gallery(w, cx));
            view = Some(gallery.clone());
            gpui_kit::base::Root::new(gallery, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(820.), px(560.)));
        cx.simulate_accessibility_activation();
        cx.update(|w, cx| w.draw(cx).clear(cx));
        let version = cx
            .debug_bounds("title-version")
            .expect("version follows the title");
        let search = cx.debug_bounds("page-search").expect("page toolbar search");
        let fps = cx.debug_bounds("gallery-fps").expect("sidebar meter");
        assert!(version.bottom() < search.top());
        assert!(search.top() >= cx.debug_bounds("window-caption").unwrap().bottom());
        assert!(fps.right() <= px(super::SIDE) && fps.bottom() <= px(560.) && fps.top() > px(420.));
        assert!(cx.debug_bounds(ENTRIES.first().unwrap().id).is_some());
        assert!(cx.debug_bounds(ENTRIES.last().unwrap().id).is_none());
        cx.update(|w, cx| {
            let scroll = &view.read(cx).model().catalog_scroll;
            scroll.set_offset(-scroll.max_offset());
            w.refresh();
            w.draw(cx).clear(cx);
        });
        assert!(cx.debug_bounds(ENTRIES.last().unwrap().id).is_some());
        for theme in [ThemeMode::Light, ThemeMode::Dark] {
            cx.update(|w, cx| elegant_ui::apply(theme, w, cx));
            for entry in ENTRIES {
                cx.update(|w, cx| {
                    view.update(cx, |ui, cx| super::open(ui, entry, w, cx));
                    w.draw(cx).clear(cx);
                });
            }
            for list in [false, true] {
                for category in Category::ALL {
                    cx.update(|w, cx| {
                        view.update(cx, |ui, cx| {
                            super::switch_section(ui, Section::Group(category), w, cx);
                            super::set_list(ui, list);
                        });
                        w.draw(cx).clear(cx);
                    });
                    let viewport = cx.debug_bounds("gallery-scroll-catalog").unwrap();
                    let entries = ENTRIES.iter().filter(|e| e.category == category);
                    for (i, entry) in entries.enumerate() {
                        let row = if list { i } else { i / 2 };
                        let height = 2. * super::BORDER
                            + if list {
                                super::list_height(category)
                            } else {
                                super::PREVIEW_HEIGHT + super::FOOTER_HEIGHT
                            };
                        let stride = height + if list { super::LIST_GAP } else { super::GAP };
                        cx.update(|w, cx| {
                            let scroll = &view.read(cx).model().catalog_scroll;
                            let top = px(row as f32 * stride).min(scroll.max_offset().y);
                            scroll.set_offset(gpui_kit::point(px(0.), -top));
                            w.refresh();
                            w.draw(cx).clear(cx);
                        });
                        let card = cx
                            .debug_bounds(entry.id)
                            .unwrap_or_else(|| panic!("missing {}", entry.id));
                        assert!(
                            card.left() >= viewport.left()
                                && card.right() <= viewport.right()
                                && card.top() >= viewport.top()
                                && card.bottom() <= viewport.bottom(),
                            "{} outside viewport: {card:?} list={list}",
                            entry.id
                        );
                        assert!(
                            (f32::from(card.size.height) - height).abs() <= 1.,
                            "{} height: {card:?} list={list}",
                            entry.id
                        );
                        // Follow the visible source button once for every demo. Full
                        // theme/layout coverage above does not depend on this click.
                        if !list && theme == ThemeMode::Light {
                            cx.simulate_click(
                                gpui_kit::point(card.left() + px(40.), card.bottom() - px(24.)),
                                Default::default(),
                            );
                            cx.update(|w, cx| {
                                assert_eq!(
                                    view.read(cx).model().detail.map(|d| d.id),
                                    Some(entry.id)
                                );
                                w.draw(cx).clear(cx);
                            });
                            assert!(
                                cx.debug_bounds("gallery-detail-preview").is_some(),
                                "{}",
                                entry.id
                            );
                            cx.simulate_keystrokes("escape");
                            cx.update(|w, cx| {
                                assert!(view.read(cx).model().detail.is_none(), "{}", entry.id);
                                w.draw(cx).clear(cx);
                            });
                        }
                    }
                }
            }
        }
    }

    #[cfg(feature = "ui-tests")]
    #[test]
    fn gallery_panels_open_and_dismiss_without_leaving_the_detail_page() {
        use gpui_kit::{AppContext, TestAppContext, px, size};
        let mut app = TestAppContext::single();
        app.update(elegant_ui::init);
        app.update(|cx| cx.set_reduce_motion(true));
        let mut view = None;
        let (_, cx) = app.add_window_view(|w, cx| {
            let gallery = cx.new(|cx| super::gallery(w, cx));
            view = Some(gallery.clone());
            gpui_kit::base::Root::new(gallery, w, cx)
        });
        let view = view.unwrap();
        cx.simulate_resize(size(px(1000.), px(700.)));
        for entry in ENTRIES
            .iter()
            .filter(|e| e.source().contains("show_panel("))
        {
            cx.update(|w, cx| {
                view.update(cx, |ui, cx| super::open(ui, entry, w, cx));
                w.draw(cx).clear(cx);
            });
            let area = cx.debug_bounds("gallery-detail-preview").unwrap();
            cx.simulate_click(area.center(), Default::default());
            cx.update(|w, cx| {
                assert!(view.read(cx).panel_open(), "{} did not open", entry.id);
                w.draw(cx).clear(cx);
            });
            cx.simulate_keystrokes("escape");
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                assert!(!view.read(cx).panel_open(), "{} did not close", entry.id);
                assert_eq!(view.read(cx).model().detail.map(|d| d.id), Some(entry.id));
            });
        }
    }
}
