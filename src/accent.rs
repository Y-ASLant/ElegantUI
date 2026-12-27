//! Opt-in Windows accent. WinRT posts a notification, GPUI applies the theme on its own thread.
use gpui_kit::{
    App, Global, Hsla,
    component::{ActiveTheme, Theme, ThemeMode},
};

#[cfg(windows)]
use windows::UI::ViewManagement::{UIColorType, UISettings};

#[derive(Default)]
struct Accent {
    #[cfg(windows)]
    watcher: Option<Watcher>,
}
impl Global for Accent {}
#[cfg(windows)]
struct Watcher {
    settings: UISettings,
    cookie: i64,
    _task: gpui_kit::Task<()>,
    _quit: gpui_kit::Subscription,
}
#[cfg(windows)]
impl Drop for Watcher {
    fn drop(&mut self) {
        let _ = self.settings.RemoveColorValuesChanged(self.cookie);
    }
}
pub fn enabled(cx: &App) -> bool {
    #[cfg(windows)]
    {
        cx.try_global::<Accent>()
            .is_some_and(|a| a.watcher.is_some())
    }
    #[cfg(not(windows))]
    {
        let _ = cx;
        false
    }
}
pub(crate) fn current(mode: ThemeMode, cx: &App) -> Hsla {
    let dark = mode == ThemeMode::Dark;
    if crate::theme::ThemeStyle::current().high_contrast {
        return crate::theme::token("accent", dark);
    }
    #[cfg(windows)]
    if let Some(watcher) = cx.try_global::<Accent>().and_then(|a| a.watcher.as_ref())
        && let Ok(color) = watcher.settings.GetColorValue(if dark {
            UIColorType::AccentLight2
        } else {
            UIColorType::AccentDark1
        })
    {
        return gpui_kit::rgb(u32::from_be_bytes([0, color.R, color.G, color.B])).into();
    }
    #[cfg(not(windows))]
    let _ = cx;
    crate::theme::token("accent", dark)
}
fn refresh(cx: &mut App) {
    let color = current(cx.theme().mode, cx);
    let theme = Theme::global_mut(cx);
    let mut tokens = theme.semantic_tokens();
    tokens.colors.primary = color;
    tokens.colors.primary_foreground =
        crate::theme::accent_ink(color, theme.mode == ThemeMode::Dark);
    tokens.colors.ring = color;
    theme.apply_semantic_tokens(&tokens);
    Theme::sync_base(cx);
    cx.refresh_windows();
}

/// Follow the current user's accent without changing Windows preferences.
/// Returns false if the platform does not provide a subscription.
pub fn follow(value: bool, cx: &mut App) -> bool {
    if !value {
        cx.set_global(Accent::default());
        refresh(cx);
        return true;
    }
    #[cfg(windows)]
    {
        let Ok(settings) = UISettings::new() else {
            return false;
        };
        let (tx, rx) = async_channel::bounded(1);
        let handler = windows::Foundation::TypedEventHandler::new(move |_, _| {
            let _ = tx.try_send(());
            Ok(())
        });
        let Ok(cookie) = settings.ColorValuesChanged(&handler) else {
            return false;
        };
        let task = cx.spawn(async move |cx| {
            while rx.recv().await.is_ok() {
                cx.update(refresh);
            }
        });
        // The Windows platform can unload WinRT before GPUI drops its
        // application globals. Unregister the handler while COM is alive.
        let quit = cx.on_app_quit(|cx| {
            cx.set_global(Accent::default());
            std::future::ready(())
        });
        cx.set_global(Accent {
            watcher: Some(Watcher {
                _quit: quit,
                settings,
                cookie,
                _task: task,
            }),
        });
        refresh(cx);
        true
    }
    #[cfg(not(windows))]
    false
}
