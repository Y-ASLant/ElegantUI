// Adapted from Argus by Argus contributors, modified for ElegantUI. AGPL-3.0-or-later.
use super::*;
use crate::design;
use crate::i18n::labels;
use widgets::{Handler, Toast, ToastKind, Tone};
impl<T: 'static> Surface<T> {
    pub fn notify_toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        let ms = match kind {
            ToastKind::Success => 3000,
            ToastKind::Info | ToastKind::Error => 5000,
        };
        self.toast_with(kind, text, ms, vec![]);
    }

    /// Shows a notice for `ms`.
    pub fn notify_toast_for(&mut self, kind: ToastKind, text: impl Into<String>, ms: u64) {
        self.toast_with(kind, text, ms, vec![]);
    }

    /// Shows a notice for `ms` with buttons under its text; at most four at a
    /// time, the oldest giving way. Returns its id.
    pub fn toast_with(
        &mut self,
        kind: ToastKind,
        text: impl Into<String>,
        ms: u64,
        actions: Vec<(String, Handler<T>)>,
    ) -> u64 {
        self.toast_titled(kind, None, text, ms, actions)
    }

    /// `toast_with` under a heading: the text below it reads as its detail.
    pub fn toast_titled(
        &mut self,
        kind: ToastKind,
        title: Option<String>,
        text: impl Into<String>,
        ms: u64,
        actions: Vec<(String, Handler<T>)>,
    ) -> u64 {
        self.overlay.toast_seq += 1;
        let id = self.overlay.toast_seq;
        let now = Instant::now();
        let live = self
            .overlay
            .toasts
            .iter()
            .filter(|t| t.leaving.is_none())
            .count();
        if live >= 4 {
            let mut excess = live - 3;
            for toast in self
                .overlay
                .toasts
                .iter_mut()
                .filter(|t| t.leaving.is_none())
            {
                if excess == 0 {
                    break;
                }
                toast.leaving = Some(now);
                excess -= 1;
            }
        }
        self.overlay.toasts.push(Toast {
            id,
            kind,
            title,
            text: text.into(),
            actions,
            born: now,
            expires: Some(now + Duration::from_millis(ms)),
            hovered: false,
            leaving: None,
        });
        id
    }

    pub fn dismiss_toast(&mut self, id: u64) {
        if let Some(toast) = self
            .overlay
            .toasts
            .iter_mut()
            .find(|t| t.id == id && t.leaving.is_none())
        {
            toast.leaving = Some(Instant::now());
        }
    }

    pub(crate) fn tick_toasts(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        for toast in &mut self.overlay.toasts {
            if toast.leaving.is_none() && toast.expires.is_some_and(|at| at <= now) {
                toast.leaving = Some(now);
            }
        }
        // Once invisible, the toast must no longer intercept clicks.
        let exit = if cx.reduce_motion() {
            Duration::ZERO
        } else {
            crate::motion::duration(design::timing::CONTROL)
        };
        self.overlay.toasts.retain(|t| {
            t.leaving
                .is_none_or(|at| now.saturating_duration_since(at) < exit)
        });

        let next = self
            .overlay
            .toasts
            .iter()
            .filter_map(|t| t.leaving.map(|at| at + exit).or(t.expires))
            .min();
        if self.overlay.wake != next {
            self.overlay.wake = next;
            self.overlay.timer = next.map(|at| {
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(at.saturating_duration_since(Instant::now()))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        this.overlay.wake = None;
                        cx.notify()
                    });
                })
            });
        }
    }
    pub fn toast_layer(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.overlay.toasts.is_empty() {
            return None;
        }
        let p = self.nav.palette;
        let reduce = cx.reduce_motion();
        let viewport = window.viewport_size();
        let width = px(380.).min(viewport.width - px(40.));

        let mut animating = false;
        let stack = div()
            .absolute()
            .right(px(20.))
            .bottom(px(40.))
            .w(width)
            .flex()
            .flex_col()
            .gap(design::space::RELATED)
            .children(self.overlay.toasts.iter().map(|toast| {
                let id = toast.id;
                let enter = if reduce {
                    1.
                } else {
                    (toast.born.elapsed().as_secs_f32()
                        / crate::motion::duration(design::timing::NAVIGATION).as_secs_f32())
                    .min(1.)
                };
                let leave = toast.leaving.map(|at| {
                    if reduce {
                        1.
                    } else {
                        (at.elapsed().as_secs_f32()
                            / crate::motion::duration(design::timing::CONTROL).as_secs_f32())
                        .min(1.)
                    }
                });
                if enter < 1. || leave.is_some_and(|l| l < 1.) {
                    animating = true;
                }
                let entered = theme::ease_out(enter);
                let left = leave.map(theme::ease_in).unwrap_or(0.);
                let (glyph, color) = match toast.kind {
                    ToastKind::Error => ("WarningIcon", p.danger),
                    ToastKind::Info => ("InfoIcon", p.accent),
                    ToastKind::Success => ("CheckIcon", p.accent),
                };
                let compact = toast.title.is_none() && toast.actions.is_empty();
                div()
                    .id(("toast", id))
                    .debug_selector(move || format!("toast-{id}"))
                    .occlude()
                    .relative()
                    .top(px((1. - entered) * 16.))
                    .left(px(left * 24.))
                    .opacity(entered * (1. - left))
                    .flex()
                    .when_else(compact, |d| d.items_center(), |d| d.items_start())
                    .gap(design::space::FIELD)
                    .pl(design::space::CONTROL)
                    .pr(design::space::RELATED)
                    .py(design::space::FIELD)
                    .border_1()
                    .border_color(p.stroke_strong)
                    .rounded(design::radius::surface())
                    // Toasts omit drop shadows and separate via border + opaque surface.
                    .bg(widgets::solid(p.flyout))
                    .text_color(p.ink)
                    .text_size(design::typography::body())
                    .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                        if let Some(toast) = this.overlay.toasts.iter_mut().find(|t| t.id == id) {
                            toast.hovered = *hovered;
                            // Held while the pointer is on it; it lingers 2.5 s after.
                            toast.expires = if *hovered {
                                None
                            } else {
                                Some(Instant::now() + Duration::from_millis(2500))
                            };
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .size(design::glyph::DEFAULT)
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .debug_selector(move || format!("toast-glyph-{id}"))
                            .when(!compact, |d| d.mt(design::space::TIGHT))
                            .child(icon(glyph, color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .debug_selector(move || format!("toast-body-{id}"))
                            .map(|d| match &toast.title {
                                Some(title) => d
                                    .child(
                                        div().font_weight(theme::LABEL_WEIGHT).child(title.clone()),
                                    )
                                    .child(
                                        div()
                                            .mt(design::space::inside(design::space::COMPACT))
                                            .line_height(relative(1.5))
                                            .text_color(p.muted)
                                            .child(toast.text.clone()),
                                    ),
                                None => d.child(toast.text.clone()),
                            })
                            .when(!toast.actions.is_empty(), |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap(design::space::ICON_TEXT)
                                        .mt(design::space::RELATED)
                                        .children(toast.actions.iter().enumerate().map(
                                            |(index, (name, run))| {
                                                let run = run.clone();
                                                self.btn_small(
                                                    format!("toast-{id}-{index}"),
                                                    name.clone(),
                                                    None,
                                                    Tone::Plain,
                                                )
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        if this.overlay.toasts.iter().any(|t| {
                                                            t.id == id && t.leaving.is_some()
                                                        }) {
                                                            return;
                                                        }
                                                        this.dismiss_toast(id);
                                                        run(this, window, cx);
                                                        cx.notify();
                                                    },
                                                ))
                                            },
                                        )),
                                )
                            }),
                    )
                    .child(
                        self.btn_small(
                            format!("toast-{id}-close"),
                            "",
                            Some("DismissIcon"),
                            Tone::Ghost,
                        )
                        .debug_selector(move || format!("toast-close-{id}"))
                        .accessibility_label(labels().close)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.dismiss_toast(id);
                            cx.notify();
                        })),
                    )
            }));
        if animating {
            crate::motion::request_frame(window, cx);
        }
        Some(
            deferred(
                anchored()
                    .position(point(px(0.), px(0.)))
                    .child(div().w(viewport.width).h(viewport.height).child(stack)),
            )
            .with_priority(50)
            .into_any_element(),
        )
    }
}
