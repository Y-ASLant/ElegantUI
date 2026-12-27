//! Per-window services for ordinary GPUI views. Installed once by elegant_ui::init.
//! The window owns the layers; no application state or static callback registry is needed.
use super::*;
use crate::{Surface, panel::Panel};

struct Layers;
impl base::RootPlugin for Surface<Layers> {
    fn has_open_layers(&self, _: &App) -> bool {
        self.panel_open() || self.menu_open() || !self.overlay.toasts.is_empty()
    }
}
pub(crate) fn install(cx: &mut App) {
    base::Root::register_plugin(cx, |_, cx: &mut Context<Surface<Layers>>| {
        let mut host = Surface::new(Layers, cx, |_, _, _| div());
        host.layers_only = true;
        host
    });
}
fn host(w: &Window, cx: &App) -> Option<Entity<Surface<Layers>>> {
    w.root::<base::Root>().flatten()?.read(cx).plugin()
}

/// A notification in the current window. The returned ID can be passed to dismiss_toast.
pub struct Toast {
    text: String,
    title: Option<String>,
    kind: ToastKind,
    duration: Option<std::time::Duration>,
    actions: Vec<(String, crate::Handler<Layers>)>,
}
impl Toast {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            title: None,
            kind: ToastKind::Info,
            duration: None,
            actions: vec![],
        }
    }
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn variant(mut self, kind: ToastKind) -> Self {
        self.kind = kind;
        self
    }
    pub fn duration(mut self, duration: std::time::Duration) -> Self {
        self.duration = Some(duration);
        self
    }
    pub fn action(
        mut self,
        text: impl Into<String>,
        click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let click = Rc::new(click);
        self.actions.push((
            text.into(),
            Rc::new(move |_, w, cx| {
                let f = click.clone();
                w.defer(cx, move |w, cx| f(w, cx));
            }),
        ));
        self
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> Option<u64> {
        let default_ms = if self.kind == ToastKind::Success {
            3000
        } else {
            5000
        };
        let ms = self.duration.map_or(default_ms, |d| {
            d.as_millis().min(u128::from(u32::MAX)) as u64
        });
        Some(host(w, cx)?.update(cx, |state, cx| {
            let id = state.toast_titled(self.kind, self.title, self.text, ms, self.actions);
            cx.notify();
            id
        }))
    }
}
pub fn dismiss_toast(id: u64, w: &mut Window, cx: &mut App) {
    if let Some(host) = host(w, cx) {
        host.update(cx, |state, cx| {
            state.dismiss_toast(id);
            cx.notify();
        });
    }
}

pub struct Menu {
    items: Vec<MenuItem>,
    on_change: Option<Callback<SharedString>>,
}
impl Menu {
    pub fn new(items: Vec<MenuItem>) -> Self {
        Self {
            items,
            on_change: None,
        }
    }
    pub fn on_change(
        mut self,
        callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }
    pub fn show_at(self, at: Point<Pixels>, w: &mut Window, cx: &mut App) -> bool {
        let Some(host) = host(w, cx) else {
            return false;
        };
        if self.items.is_empty() {
            return false;
        }
        host.update(cx, |s, cx| {
            s.show_menu(at, self.items, w, cx, move |_, key, w, cx| {
                if let Some(f) = self.on_change.clone() {
                    w.defer(cx, move |w, cx| f(&key, w, cx));
                }
            })
        });
        true
    }
}
pub fn dismiss_menu(w: &mut Window, cx: &mut App) {
    if let Some(host) = host(w, cx) {
        host.update(cx, |s, cx| s.dismiss_menu(w, cx));
    }
}

/// Dialog and sheet share one builder. Persistent state belongs in the supplied view entity.
pub struct Dialog(Panel<Layers>);
impl Dialog {
    pub fn new<E: IntoElement>(
        title: impl Into<SharedString>,
        body: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self(Panel::new(title, move |_, w, cx| body(w, cx)))
    }
    /// A fixed action area below the scrollable dialog content.
    pub fn footer<E: IntoElement>(
        self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self(self.0.footer(move |_, w, cx| draw(w, cx)))
    }
    /// Run the primary action when Enter is pressed on the dialog itself.
    pub fn on_enter(self, accept: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        let accept = Rc::new(accept);
        Self(self.0.on_enter(move |_, w, cx| {
            let accept = accept.clone();
            w.defer(cx, move |w, cx| accept(w, cx));
        }))
    }
    pub fn width(self, width: Pixels) -> Self {
        Self(self.0.width(width))
    }
    pub fn sheet(self) -> Self {
        Self(self.0.sheet())
    }
    pub fn close_on_outside(self, enabled: bool) -> Self {
        Self(self.0.close_on_outside(enabled))
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> bool {
        let Some(host) = host(w, cx) else {
            return false;
        };
        host.update(cx, |state, cx| state.show_panel(self.0, w, cx));
        true
    }
}
pub fn dismiss_dialog(w: &mut Window, cx: &mut App) {
    if let Some(host) = host(w, cx) {
        host.update(cx, |s, cx| s.dismiss_panel(w, cx));
    }
}
