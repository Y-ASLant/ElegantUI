//! Optional single-window bootstrap. Embedded views can still use `kit::open_window`.
use crate::kit::component::ThemeMode;
use crate::{
    Assets,
    kit::*,
    theme::{Material, ThemeStyle},
};

/// Application defaults for ordinary desktop views. Follows the system until
/// [`theme`](Self::theme) is used. The theme is shared by the GPUI app.
///
/// ```no_run
/// use elegant_ui::prelude::*;
/// struct Home;
/// impl Render for Home {
///     fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
///         Label::new("Hello")
///     }
/// }
/// ElegantApp::new().title("Example").size(480., 320.).run(|_, _| Home);
/// ```
#[derive(Default)]
#[must_use]
pub struct ElegantApp {
    title: Option<SharedString>,
    size: Option<Size<Pixels>>,
    mode: Option<ThemeMode>,
    style: ThemeStyle,
    locale: Option<String>,
}

impl ElegantApp {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Initial client size in logical pixels.
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Some(size(px(width.max(1.)), px(height.max(1.))));
        self
    }

    pub fn theme(mut self, mode: ThemeMode) -> Self {
        self.mode = Some(mode);
        self
    }

    pub fn follow_system(mut self) -> Self {
        self.mode = None;
        self
    }

    /// Replace the complete profile, including its material.
    pub fn style(mut self, style: ThemeStyle) -> Self {
        self.style = style;
        self
    }

    pub fn material(mut self, material: Material) -> Self {
        self.style.tokens.material = material;
        self
    }

    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    fn options(&self, cx: &App) -> WindowOptions {
        let mut options = WindowOptions {
            window_background: self.style.preferred_background(),
            ..Default::default()
        };
        if let Some(bounds) = self.size {
            options.window_bounds = Some(WindowBounds::centered(None, bounds, cx));
        }
        if let Some(title) = &self.title {
            options.titlebar.get_or_insert_with(Default::default).title = Some(title.clone());
        }
        options
    }

    fn install(&self, w: &mut Window, cx: &mut App) {
        self.style
            .apply(self.mode.unwrap_or_else(|| w.appearance().into()), w, cx);
        if self.mode.is_none() {
            w.observe_window_appearance(|w, cx| {
                crate::apply(w.appearance().into(), w, cx);
                cx.refresh_windows();
            })
            .detach();
        }
        crate::theme::mica(self.style.tokens.material != Material::Solid, w, cx);
    }

    /// Open a root view in an existing app. The host owns assets, locale and
    /// shutdown. Use the low-level window API for independently managed themes.
    pub fn open<V: Render>(
        self,
        cx: &mut App,
        create: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> Task<anyhow::Result<(AnyWindowHandle, Entity<V>)>> {
        crate::init(cx);
        crate::kit::open_window(self.options(cx), cx, move |w, cx| {
            self.install(w, cx);
            cx.new(|cx| create(w, cx))
        })
    }

    /// Run the event loop and quit when the last window closes.
    pub fn run<V: Render>(self, create: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static) {
        crate::kit::application()
            .with_assets(Assets)
            .run(move |cx| {
                crate::init(cx);
                if let Some(locale) = &self.locale {
                    crate::set_locale(locale, cx);
                }
                cx.on_window_closed(|cx, _| {
                    if cx.windows().is_empty() {
                        cx.quit();
                    }
                })
                .detach();
                self.open(cx, create).detach_and_log_err(cx);
                cx.activate(true);
            });
    }
}
