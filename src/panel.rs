//! Modal surfaces and side sheets with transition timing.
use super::*;
use crate::i18n::labels;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Center,
    Right,
}

type Body<T> = Rc<dyn Fn(&Surface<T>, &mut Window, &mut Context<Surface<T>>) -> AnyElement>;

pub struct Panel<T: 'static> {
    title: SharedString,
    width: Pixels,
    placement: Placement,
    body: Body<T>,
    footer: Option<Body<T>>,
    accept: Option<Handler<T>>,
    outside: bool,
}
impl<T: 'static> Panel<T> {
    pub fn new<E: IntoElement>(
        title: impl Into<SharedString>,
        draw: impl Fn(&Surface<T>, &mut Window, &mut Context<Surface<T>>) -> E + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            width: px(456.),
            placement: Placement::Center,
            body: Rc::new(move |ui, w, cx| draw(ui, w, cx).into_any_element()),
            outside: false,
            footer: None,
            accept: None,
        }
    }
    /// Fixed action area, independent of the scrolling content.
    pub fn footer<E: IntoElement>(
        mut self,
        draw: impl Fn(&Surface<T>, &mut Window, &mut Context<Surface<T>>) -> E + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(move |ui, w, cx| draw(ui, w, cx).into_any_element()));
        self
    }
    /// Invoked by Enter when the panel itself owns focus.
    pub fn on_enter(
        mut self,
        accept: impl Fn(&mut Surface<T>, &mut Window, &mut Context<Surface<T>>) + 'static,
    ) -> Self {
        self.accept = Some(Rc::new(accept));
        self
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width;
        self
    }
    pub fn sheet(mut self) -> Self {
        self.placement = Placement::Right;
        self.outside = true;
        self
    }
    pub fn close_on_outside(mut self, value: bool) -> Self {
        self.outside = value;
        self
    }
}
pub(crate) struct Active<T: 'static> {
    spec: Panel<T>,
    born: Instant,
    exit: Option<Instant>,
    focus: FocusHandle,
    scope: FocusHandle,
    restore: Option<FocusHandle>,
    scroll: ScrollHandle,
}

const SCRIM: Duration = crate::design::timing::CONTROL;

fn dim(elapsed: Duration, leaving: Option<Duration>) -> f32 {
    let fraction = |t: Duration| (t.as_secs_f32() / SCRIM.as_secs_f32()).min(1.);
    match leaving {
        Some(left) => (fraction(elapsed.saturating_sub(left)) - fraction(left)).max(0.),
        None => fraction(elapsed),
    }
}

impl<T: 'static> Surface<T> {
    pub fn show_panel(&mut self, spec: Panel<T>, w: &mut Window, cx: &mut Context<Self>) {
        self.close_select();
        self.dismiss_menu(w, cx);
        let restore = self
            .overlay
            .panel
            .take()
            .and_then(|active| active.restore)
            .or_else(|| w.focused(cx));
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        self.overlay.panel = Some(Active {
            spec,
            born: cx.background_executor().now(),
            exit: None,
            focus,
            scope: cx.focus_handle(),
            restore,
            scroll: ScrollHandle::new(),
        });
        cx.notify();
    }
    pub fn panel_open(&self) -> bool {
        self.overlay.panel.is_some()
    }
    pub fn dismiss_panel(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.close_select();
        self.dismiss_menu(w, cx);
        if let Some(active) = &mut self.overlay.panel {
            active
                .exit
                .get_or_insert_with(|| cx.background_executor().now());
            cx.notify();
        }
    }

    pub(crate) fn panel_layer(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let active = self.overlay.panel.as_ref()?;
        let now = cx.background_executor().now();
        let elapsed = crate::motion::elapsed(now.saturating_duration_since(active.born));
        let leaving = active
            .exit
            .map(|t| crate::motion::elapsed(now.saturating_duration_since(t)));
        let still = cx.reduce_motion();
        if leaving.is_some_and(|t| still || t >= SCRIM) {
            if let Some(handle) = &active.restore {
                handle.focus(w, cx);
            }
            self.overlay.panel = None;
            return None;
        }
        let pose = presence::pose(
            if still {
                Duration::from_secs(1)
            } else {
                elapsed
            },
            leaving,
        );
        if !pose.settled || leaving.is_some() {
            crate::motion::request_frame(w, cx);
        }
        let level = if still { 1. } else { dim(elapsed, leaving) };
        let p = self.palette();
        let size = w.viewport_size();
        let sheet = active.spec.placement == Placement::Right;
        let width = active.spec.width.min(size.width - px(32.)).max(px(1.));
        // A composited surface is scaled here. Public GPUI lays out inside
        // the animated frame, so keep child measurements at the final width.
        // Otherwise a Dock or Grid can persist a transient 96% split ratio.
        let inner = (width - px(2.)).max(px(0.));
        let outside = active.spec.outside;
        let focus = active.focus.clone();
        let scope = active.scope.clone();
        let body = (active.spec.body)(self, w, cx);
        let accept = active.spec.accept.clone();
        let footer = active.spec.footer.as_ref().map(|draw| {
            div()
                .debug_selector(|| "panel-footer".into())
                .w(inner)
                .flex()
                .items_center()
                .justify_end()
                .flex_shrink_0()
                .gap(crate::design::space::RELATED)
                .px(crate::design::space::PANEL)
                .py(crate::design::space::SECTION)
                .border_t_1()
                .border_color(p.stroke)
                .bg(p.layer)
                .rounded_b(crate::design::radius::surface())
                .child(draw(self, w, cx))
        });
        let mut frame = div()
            .id("elegant-panel")
            .debug_selector(|| "elegant-panel".into())
            .relative()
            .occlude()
            .flex()
            .flex_col()
            .text_size(crate::design::typography::body())
            .role(Role::Dialog)
            .aria_label(active.spec.title.clone())
            .track_focus(&scope)
            .tab_group()
            .w(width)
            .items_center()
            .overflow_hidden()
            .max_h(size.height - px(32.))
            .when(sheet, |e| {
                e.h(size.height - px(32.))
                    .left(width * (1. - theme::ease_out(level)))
            })
            .border_1()
            .border_color(p.stroke_strong)
            .bg(widgets::solid(p.flyout))
            .rounded(crate::design::radius::surface())
            .shadow(widgets::flyout_shadow(p.dark))
            .child(
                div()
                    // Focus an accessible descendant so Narrator announces
                    // the dialog title as context, not twice as its own name.
                    .id("panel-heading")
                    .role(Role::Group)
                    .track_focus(&focus)
                    .flex()
                    .items_center()
                    .justify_between()
                    .w(inner)
                    .pl(crate::design::space::PANEL)
                    .pr(crate::design::space::SECTION)
                    .pt(crate::design::space::RELATED)
                    .h(px(64.))
                    .flex_shrink_0()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_family(theme::display_font())
                            .text_size(crate::design::typography::title())
                            .font_weight(theme::LABEL_WEIGHT)
                            .text_color(p.ink)
                            .child(active.spec.title.clone()),
                    )
                    .child(
                        self.btn("dismiss-panel", "", Some("DismissIcon"), Tone::Ghost)
                            .debug_selector(|| "dismiss-panel".into())
                            .accessibility_label(labels().close)
                            .on_click(cx.listener(|ui, _, w, cx| ui.dismiss_panel(w, cx))),
                    ),
            )
            .child(
                div()
                    .id("panel-body")
                    .debug_selector(|| "panel-body".into())
                    .w(inner)
                    .min_h_0()
                    .when(sheet, |d| d.flex_1())
                    .overflow_y_scroll()
                    .track_scroll(&active.scroll)
                    .child(
                        div()
                            .px(crate::design::space::PANEL)
                            .pb(crate::design::space::PANEL)
                            .child(body),
                    )
                    .child(scrollbar::scrollbar("panel-scroll", &active.scroll, p.dark)),
            )
            .children(footer);
        if leaving.is_some() {
            frame = frame.child(div().absolute().inset_0().occlude());
        }
        let layer = div()
            .id("elegant-modal")
            .size_full()
            .relative()
            .flex()
            .items_center()
            .when(leaving.is_some(), |layer| {
                layer.capture_key_down(|_, _, cx| cx.stop_propagation())
            })
            .occlude()
            .when_else(sheet, |e| e.justify_end().pr_4(), |e| e.justify_center())
            .on_key_down(cx.listener(move |ui, event: &KeyDownEvent, w, cx| {
                if ui.select_in(w) || ui.menu_open() {
                    return;
                }
                if leaving.is_some() {
                    cx.stop_propagation();
                    return;
                }
                match event.keystroke.key.as_str() {
                    "enter"
                        if focus.is_focused(w)
                            && !event.is_held
                            && !event.keystroke.modifiers.modified() =>
                    {
                        let Some(accept) = &accept else {
                            return;
                        };
                        accept(ui, w, cx);
                    }
                    "escape" => ui.dismiss_panel(w, cx),
                    "tab" => {
                        if event.keystroke.modifiers.shift {
                            w.focus_prev(cx)
                        } else {
                            w.focus_next(cx)
                        }
                        if !scope.contains_focused(w, cx) {
                            focus.focus(w, cx);
                        }
                    }
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(theme::token("scrim", p.dark).opacity(level))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |ui, _, w, cx| {
                            if outside {
                                ui.dismiss_panel(w, cx);
                            }
                            cx.stop_propagation();
                        }),
                    ),
            )
            .child(pose.value.paint(frame));
        Some(div().absolute().inset_0().child(layer).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::dim;
    use std::time::Duration;
    #[test]
    fn reversing_the_scrim_keeps_its_current_level() {
        let ms = Duration::from_millis;
        assert_eq!(dim(ms(70), None), dim(ms(70), Some(ms(0))));
        assert_eq!(dim(ms(140), Some(ms(70))), 0.);
        assert_eq!(dim(ms(700), None), 1.);
    }
}
