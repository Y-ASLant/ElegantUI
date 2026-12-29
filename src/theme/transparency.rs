//! Read system policy once and refresh all windows when either setting changes.
//! The user's requested material remains in the theme while effects are off.
use gpui_kit::{App, Global, Subscription, Task};
use windows::{
    Foundation::TypedEventHandler,
    UI::ViewManagement::{AccessibilitySettings, UISettings},
};

#[derive(Default)]
struct Policy {
    allowed: bool,
    watcher: Option<Watcher>,
}
impl Global for Policy {}

struct Watcher {
    settings: UISettings,
    accessibility: AccessibilitySettings,
    effects: Option<i64>,
    contrast: Option<i64>,
    colors: Option<i64>,
    _task: Task<()>,
    _quit: Subscription,
}

impl Drop for Watcher {
    fn drop(&mut self) {
        if let Some(cookie) = self.effects {
            let _ = self.settings.RemoveAdvancedEffectsEnabledChanged(cookie);
        }
        if let Some(cookie) = self.contrast {
            let _ = self.accessibility.RemoveHighContrastChanged(cookie);
        }
        if let Some(cookie) = self.colors {
            let _ = self.settings.RemoveColorValuesChanged(cookie);
        }
    }
}

fn read(settings: &UISettings, accessibility: &AccessibilitySettings) -> bool {
    settings.AdvancedEffectsEnabled().unwrap_or(false)
        && !accessibility.HighContrast().unwrap_or(true)
}

pub(super) fn allowed(cx: &App) -> bool {
    cx.try_global::<Policy>().is_some_and(|p| p.allowed)
}

pub(super) fn init(cx: &mut App) {
    if cx.is_test() {
        return;
    }
    let (Ok(settings), Ok(accessibility)) = (UISettings::new(), AccessibilitySettings::new())
    else {
        return;
    };
    let (tx, rx) = async_channel::bounded(1);
    // Unpackaged Win32 processes can query HighContrast even when its
    // change event returns ERROR_NOT_FOUND. Keep the other subscriptions.
    let notify = |tx: async_channel::Sender<()>| {
        TypedEventHandler::new(move |_, _| {
            let _ = tx.try_send(());
            Ok(())
        })
    };
    let effects = settings
        .AdvancedEffectsEnabledChanged(&notify(tx.clone()))
        .ok();
    let colors = settings.ColorValuesChanged(&notify(tx.clone())).ok();
    let contrast = accessibility
        .HighContrastChanged(&TypedEventHandler::new(move |_, _| {
            let _ = tx.try_send(());
            Ok(())
        }))
        .ok();
    let task = cx.spawn(async move |cx| {
        while rx.recv().await.is_ok() {
            cx.update(|cx| {
                let policy = cx.global_mut::<Policy>();
                if let Some(w) = &policy.watcher {
                    policy.allowed = read(&w.settings, &w.accessibility);
                    cx.refresh_windows();
                }
            });
        }
    });
    // Unsubscribe while WinRT is still initialized on the UI thread.
    let quit = cx.on_app_quit(|cx| {
        cx.set_global(Policy::default());
        std::future::ready(())
    });
    cx.set_global(Policy {
        allowed: read(&settings, &accessibility),
        watcher: Some(Watcher {
            settings,
            accessibility,
            effects,
            contrast,
            colors,
            _task: task,
            _quit: quit,
        }),
    });
}
