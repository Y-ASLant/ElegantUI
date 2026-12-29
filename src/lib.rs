//! Fluent-style components for GPUI Kit.
//!
//! Import [`prelude`] for ordinary views. Call [`init`] once during application
//! startup, use [`Assets`] as the asset source and call [`apply`] when a window
//! opens or the application changes theme. [`kit`] re-exports the exact GPUI
//! Kit version used by this crate.
//!
//! # Controlled values
//!
//! ```
//! use elegant_ui::prelude::*;
//!
//! struct SettingsView { enabled: bool }
//! impl Render for SettingsView {
//!     fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
//!         Switch::new("notifications")
//!             .label("Notifications")
//!             .checked(self.enabled)
//!             .on_change(cx.listener(|view, next: &bool, _, cx| {
//!                 view.enabled = *next;
//!                 cx.notify();
//!             }))
//!     }
//! }
//! ```
//!
//! Keep long-lived state such as an [`component::InputState`] in an entity
//! owned by the view. Construct the lightweight elements during each render.
//! Use stable IDs for controls that animate, receive focus or hold local state.
//!
//! Default builds include general components and syntax highlighting.
//! Only the optional `models` feature exposes application-specific models. The `ui-tests` feature enables GPUI's virtual
//! window test platform and the optional Gallery tour.

/// Version of the active ElegantUI distribution.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// GPUI Kit with ElegantUI's frame compositor installed at application startup.
pub mod kit {
    pub use crate::renderer::application;
    #[doc(no_inline)]
    pub use gpui_kit::*;
}
pub use renderer::application;
mod app;
pub use app::ElegantApp;
pub mod assets;
pub mod bounce;
pub mod gesture;
pub mod held_order;

pub use table::grid;
pub mod prelude;
pub mod presence;

pub mod selection;
pub mod star;

pub mod accent;
pub mod caption;
pub mod charts;
pub mod component;
pub mod controls;
pub mod core_grid;

pub mod dashboard;
pub mod design;
pub mod dialogs;

pub mod flip;
pub mod fonts;

pub mod hotkey;
pub mod i18n;
mod icon_motion;
pub mod inline;
pub use i18n::set_locale;

pub mod flow;
pub mod layout;
pub mod menu;
mod menu_presence;

pub mod animation;
pub mod motion;
pub mod panel;
pub mod patterns;
pub mod platform;
pub mod recorder;
pub mod reorder;
pub mod scrollbar;
pub mod search_fold;
pub mod section_search;
pub mod settings;
pub mod viewport;

pub mod renderer;
pub mod table;
pub mod theme;
mod theme_profile;
mod toasts;
mod wheel;
pub use wheel::set_reduce_motion;
pub mod transition;
pub mod treemap;
pub mod units;

pub mod widgets;
// The adapter also builds as part of the example, outside this crate.
#[cfg(feature = "models")]
extern crate self as elegant_ui;
#[cfg(feature = "models")]
pub mod models;

// Register demo actions only once when the binary and the optional host
// are both linked into the same process.
#[cfg(feature = "showcase")]
#[doc(hidden)]
pub mod gallery_actions {
    gpui_kit::actions!(gallery_sort, [ByName, BySize]);
}

/// Optional executable Gallery host for examples that require complex demo state.
/// Omitted from standard applications unless explicitly enabled.
#[cfg(all(feature = "showcase", not(test)))]
#[path = "../examples/gallery.rs"]
pub mod showcase;
// Compatibility for applications that imported these names before the split.
pub use assets::Assets;
use gpui_kit::{
    component::input::{Input, InputState},
    prelude::FluentBuilder as _,
    *,
};
#[cfg(feature = "models")]
#[doc(hidden)]
pub use models::{
    cores, domain, featured, heat, history, kernel_fade, monitor, rate_scale, stage, value_format,
};
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};
pub use theme::{Palette, icon};
pub use widgets::{ButtonExt, Handler, ToastKind, Tone};

struct Installed;
impl Global for Installed {}

/// Register GPUI Kit behaviors, focus handling, overlay hosts and motion state.
/// Call once in the application startup closure, before opening windows.
pub fn init(cx: &mut App) {
    if cx.has_global::<Installed>() {
        return;
    }
    gpui_kit::init(cx);
    motion::init(cx);
    menu_presence::init(cx);
    theme::install_surface(cx);
    component::install(cx);
    theme::init_materials(cx);
    cx.set_global(Installed);
}
/// Install the application palette and refresh the window's appearance.
pub fn apply(mode: kit::component::ThemeMode, window: &mut Window, cx: &mut App) {
    theme::apply(mode, window, cx);
    scrollbar::style_library(Palette::current(cx).dark, cx);
}
struct Navigation {
    located: Option<(String, Instant)>,
    palette: Palette,
    anchors: Rc<RefCell<HashMap<SharedString, Bounds<Pixels>>>>,
    widget_focus: RefCell<HashMap<SharedString, FocusHandle>>,
    icon_motions: icon_motion::IconMotions,
}
struct Overlay<T: 'static> {
    menu: Option<menu::Popup<T>>,
    menu_exit: Option<menu::Closing>,
    panel: Option<panel::Active<T>>,
    toasts: Vec<widgets::Toast<T>>,
    toast_seq: u64,
    timer: Option<Task<()>>,
    wake: Option<Instant>,
    select: Option<widgets::OpenSelect<T>>,
    select_leaving: Option<(widgets::OpenSelect<T>, Instant)>,
}
type Draw<T> = Rc<dyn Fn(&mut Surface<T>, &mut Window, &mut Context<Surface<T>>) -> AnyElement>;
/// Per-view control state and overlay host. T is supplied by the application.
pub struct Surface<T: 'static> {
    model: T,
    layers_only: bool,
    draw: Draw<T>,
    nav: Navigation,
    overlay: Overlay<T>,
}
impl<T: 'static> Surface<T> {
    pub fn new<E: IntoElement>(
        model: T,
        cx: &App,
        draw: impl Fn(&mut Self, &mut Window, &mut Context<Self>) -> E + 'static,
    ) -> Self {
        Self {
            model,
            layers_only: false,
            draw: Rc::new(move |ui, w, cx| draw(ui, w, cx).into_any_element()),
            nav: Navigation {
                located: None,
                palette: Palette::current(cx),
                anchors: Default::default(),
                widget_focus: Default::default(),
                icon_motions: Default::default(),
            },
            overlay: Overlay {
                menu: None,
                menu_exit: None,
                panel: None,
                toasts: Vec::new(),
                toast_seq: 0,
                timer: None,
                wake: None,
                select: None,
                select_leaving: None,
            },
        }
    }
    pub fn model(&self) -> &T {
        &self.model
    }
    pub fn model_mut(&mut self) -> &mut T {
        &mut self.model
    }
    pub fn palette(&self) -> Palette {
        self.nav.palette
    }
    pub fn open_list_mut(&mut self) -> Option<&mut widgets::OpenSelect<T>> {
        self.overlay.select.as_mut()
    }
}
impl<T: 'static> Render for Surface<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.nav.palette = Palette::for_surface(window, cx, theme::MaterialLayer::Card);
        self.nav.icon_motions.set_still(cx.reduce_motion());
        if let Some((_, at)) = &self.nav.located {
            if cx.reduce_motion() || at.elapsed().as_secs_f32() >= 1.8 {
                self.nav.located = None;
            } else {
                crate::motion::request_frame(window, cx);
            }
        }
        let content = (self.draw.clone())(self, window, cx);
        self.tick_toasts(cx);
        if self
            .overlay
            .select_leaving
            .as_ref()
            .is_some_and(|(_, at)| cx.reduce_motion() || at.elapsed() >= Duration::from_millis(83))
        {
            self.overlay.select_leaving = None;
        }
        div()
            .relative()
            .size_full()
            .when(!self.layers_only, |d| d.bg(theme::window_fill(window, cx)))
            .text_color(self.nav.palette.ink)
            .text_size(crate::design::typography::body())
            .child(content)
            .children(self.panel_layer(window, cx))
            .children(self.menu_layer(window, cx))
            .children(self.toast_layer(window, cx))
            .children(self.select_overlay(window, cx))
    }
}
#[cfg(all(test, feature = "ui-tests"))]
mod ui_tests;
