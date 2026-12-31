//! Per-window services for ordinary GPUI views. Installed once by elegant_ui::init.
//! The window owns the layers; no application state or static callback registry is needed.
use super::*;
use crate::{Surface, panel::Panel};

#[derive(Default)]
struct Layers {
    // The Kit stack owns each builder. A weak marker expires when Kit
    // removes it, including on Escape and outside click.
    dialogs: Vec<(dialog::DialogId, std::rc::Weak<()>)>,
}
impl base::RootPlugin for Surface<Layers> {
    fn has_open_layers(&self, _: &App) -> bool {
        self.panel_open() || self.menu_open() || !self.overlay.toasts.is_empty()
    }
}
pub(crate) fn install(cx: &mut App) {
    base::Root::register_plugin(cx, |_, cx: &mut Context<Surface<Layers>>| {
        let mut host = Surface::new(Layers::default(), cx, |_, _, _| div());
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

type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type NativeOptions = Rc<dyn Fn(dialog::Dialog) -> dialog::Dialog>;
type Accept = Rc<dyn Fn(&mut Window, &mut App)>;

/// Dialog and sheet share one builder. Plain panels keep the Fluent host.
/// Kit-only modal options opt into the window's dialog stack.
#[derive(Clone)]
pub struct Dialog(DialogOptions);

#[derive(Clone)]
struct DialogOptions {
    title: SharedString,
    body: Draw,
    footer: Option<Draw>,
    accept: Option<Accept>,
    width: Pixels,
    outside: bool,
    sheet: bool,
    native: Option<NativeOptions>,
}
impl Dialog {
    /// Whether a Fluent panel, a sheet (including its exit transition), or a
    /// Kit dialog occupies this window. Useful for guarding a close request.
    pub fn is_open(w: &mut Window, cx: &mut App) -> bool {
        w.has_active_dialog(cx) || host(w, cx).is_some_and(|host| host.read(cx).panel_open())
    }

    pub fn new<E: IntoElement>(
        title: impl Into<SharedString>,
        body: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self(DialogOptions {
            title: title.into(),
            body: Rc::new(move |w, cx| body(w, cx).into_any_element()),
            footer: None,
            accept: None,
            width: px(456.),
            outside: false,
            sheet: false,
            native: None,
        })
    }
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.0.title = title.into();
        self
    }
    pub fn footer<E: IntoElement>(
        mut self,
        draw: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.0.footer = Some(Rc::new(move |w, cx| draw(w, cx).into_any_element()));
        self
    }
    pub fn on_enter(mut self, accept: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0.accept = Some(Rc::new(accept));
        self
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.0.width = width;
        self
    }
    pub fn w(self, width: impl Into<Pixels>) -> Self {
        self.width(width.into())
    }
    pub fn sheet(mut self) -> Self {
        self.0.sheet = true;
        self.0.outside = true;
        self
    }
    pub fn close_on_outside(mut self, enabled: bool) -> Self {
        self.0.outside = enabled;
        self
    }
    pub fn overlay_closable(self, enabled: bool) -> Self {
        self.close_on_outside(enabled)
    }
    /// Compose additional Kit options, preserving the body's retained entities.
    pub fn configure_dialog(
        mut self,
        f: impl Fn(dialog::Dialog) -> dialog::Dialog + 'static,
    ) -> Self {
        let before = self.0.native.take();
        self.0.native = Some(Rc::new(move |d| {
            f(match &before {
                Some(g) => g(d),
                None => d,
            })
        }));
        self
    }
    pub fn max_w(self, width: impl Into<Pixels>) -> Self {
        let width = width.into();
        self.configure_dialog(move |d| d.max_w(width))
    }
    pub fn margin_top(self, top: impl Into<Pixels>) -> Self {
        let top = top.into();
        self.configure_dialog(move |d| d.margin_top(top))
    }
    pub fn centered(self) -> Self {
        self.configure_dialog(|d| d.centered())
    }
    pub fn overlay(self, visible: bool) -> Self {
        self.configure_dialog(move |d| d.overlay(visible))
    }
    pub fn keyboard(self, enabled: bool) -> Self {
        self.configure_dialog(move |d| d.keyboard(enabled))
    }
    pub fn close_button(self, visible: bool) -> Self {
        self.configure_dialog(move |d| d.close_button(visible))
    }
    pub fn entrance(self, value: dialog::DialogEntrance) -> Self {
        self.configure_dialog(move |d| d.entrance(value))
    }
    pub fn button_props(self, props: dialog::DialogButtonProps) -> Self {
        self.configure_dialog(move |d| d.button_props(props.clone()))
    }
    pub fn content(
        self,
        draw: impl Fn(dialog::DialogContent, &mut Window, &mut App) -> dialog::DialogContent + 'static,
    ) -> Self {
        let draw = Rc::new(draw);
        self.configure_dialog(move |d| {
            let draw = draw.clone();
            d.content(move |body, w, cx| draw(body, w, cx))
        })
    }
    pub fn on_ok(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static) -> Self {
        let f = Rc::new(f);
        self.configure_dialog(move |d| {
            let f = f.clone();
            d.on_ok(move |e, w, cx| f(e, w, cx))
        })
    }
    pub fn on_cancel(
        self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        let f = Rc::new(f);
        self.configure_dialog(move |d| {
            let f = f.clone();
            d.on_cancel(move |e, w, cx| f(e, w, cx))
        })
    }
    pub fn on_close(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let f = Rc::new(f);
        self.configure_dialog(move |d| {
            let f = f.clone();
            d.on_close(move |e, w, cx| f(e, w, cx))
        })
    }
    pub fn trigger(self, trigger: impl IntoElement) -> impl IntoElement {
        let keyboard = self.clone();
        div()
            .id((ElementId::from(self.0.title.clone()), "dialog-trigger"))
            .on_key_down(move |ev, w, cx| {
                if !ev.is_held
                    && !ev.keystroke.modifiers.modified()
                    && matches!(ev.keystroke.key.as_str(), "enter" | "space")
                {
                    keyboard.clone().show(w, cx);
                    cx.stop_propagation();
                }
            })
            .on_click(move |_, w, cx| {
                self.clone().show(w, cx);
                cx.stop_propagation();
            })
            .child(trigger)
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> bool {
        let Some(host) = host(w, cx) else {
            return false;
        };
        let DialogOptions {
            title,
            body,
            footer,
            accept,
            width,
            outside,
            sheet,
            native,
        } = self.0;
        if let Some(configure) = native {
            let lifetime = Rc::new(());
            let marker = Rc::downgrade(&lifetime);
            let id = w.open_dialog(cx, move |d, w, cx| {
                let _keep_alive = &lifetime;
                let d = d
                    .title(title.clone())
                    .width(width)
                    .overlay_closable(outside)
                    .child(body(w, cx))
                    .when_some(footer.as_ref(), |d, f| d.footer(f(w, cx)))
                    .when_some(accept.clone(), |d, f| {
                        d.on_ok(move |_, w, cx| {
                            f(w, cx);
                            false
                        })
                    });
                configure(d)
            });
            host.update(cx, |s, _| {
                let dialogs = &mut s.model_mut().dialogs;
                dialogs.retain(|(_, marker)| marker.strong_count() > 0);
                dialogs.push((id, marker));
            });
            return true;
        }
        let mut spec = Panel::new(title, move |_, w, cx| body(w, cx)).width(width);
        if sheet {
            spec = spec.sheet();
        }
        if let Some(draw) = footer {
            spec = spec.footer(move |_, w, cx| draw(w, cx));
        }
        if let Some(accept) = accept {
            spec = spec.on_enter(move |_, w, cx| {
                let accept = accept.clone();
                w.defer(cx, move |w, cx| accept(w, cx));
            });
        }
        host.update(cx, |state, cx| {
            state.show_panel(spec.close_on_outside(outside), w, cx)
        });
        true
    }
}
pub fn dismiss_dialog(w: &mut Window, cx: &mut App) {
    if let Some(host) = host(w, cx) {
        if w.has_active_dialog(cx)
            && let Some(id) = host.update(cx, |s, _| {
                let dialogs = &mut s.model_mut().dialogs;
                dialogs.retain(|(_, marker)| marker.strong_count() > 0);
                dialogs.pop().map(|(id, _)| id)
            })
        {
            w.close_dialog_by_id(id, cx);
        } else {
            host.update(cx, |s, cx| s.dismiss_panel(w, cx));
        }
    }
}
