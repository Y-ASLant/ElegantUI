//! Desktop layout and navigation for section rails, toolbars and detail views.
use super::*;
use crate::design;
use crate::i18n::labels;
use gpui_kit::base::{LogicalStyledExt, Tab, Tabs};

/// A shrinkable horizontal group with the standard related-control gap.
pub fn row() -> Div {
    div()
        .flex()
        .items_center()
        .min_w_0()
        .gap(design::space::scaled(design::space::RELATED))
}

/// A horizontal group that mirrors the order of its children in RTL locales.
/// Use `row()` for fixed physical order, for example a media timeline.
pub fn row_for(cx: &App) -> Div {
    row().flex_row_dir(cx).justify_flex_start()
}

/// A vertical group using the same spacing as a row. Override with `gap`.
pub fn column() -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .gap(design::space::scaled(design::space::RELATED))
}

/// Relative container for an ordinary child and absolutely positioned overlays.
pub fn stack() -> Div {
    div().relative().min_w_0().min_h_0()
}

/// Consume the remaining space in either a row or a column.
pub fn spacer() -> Div {
    div().flex_1().min_w_0().min_h_0()
}

/// Build a keyed subtree during layout, after the ancestors' IDs are in scope.
/// Use a stable data key in loops, so reordering does not move local input state.
pub fn instance<V: Render>(
    id: impl Into<ElementId>,
    cx: &Context<V>,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> AnyElement + 'static,
) -> AnyElement {
    div()
        .id(id)
        .min_w_0()
        .child(Instance {
            owner: cx.entity(),
            build,
        })
        .into_any_element()
}

#[derive(IntoElement)]
struct Instance<V: Render, F: FnOnce(&mut Window, &mut Context<V>) -> AnyElement + 'static> {
    owner: Entity<V>,
    build: F,
}

impl<V: Render, F: FnOnce(&mut Window, &mut Context<V>) -> AnyElement + 'static> RenderOnce
    for Instance<V, F>
{
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.owner.update(cx, |_, cx| (self.build)(w, cx))
    }
}

pub fn panel(p: Palette) -> Div {
    div()
        .relative()
        .rounded(design::radius::surface())
        .border_1()
        .border_color(p.stroke)
        .bg(p.layer)
        .overflow_hidden()
}
/// A toolbar with fixed physical order. Use [`toolbar_for`] for reading order.
pub fn toolbar() -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .flex_shrink_0()
        .h(theme::dimension("toolbarHeight"))
}
/// A toolbar that starts on the right in right-to-left locales.
pub fn toolbar_for(cx: &App) -> Div {
    toolbar().flex_row_dir(cx).justify_flex_start()
}
pub fn heading(p: Palette, text: impl Into<SharedString>) -> Div {
    div()
        .text_color(p.ink)
        .font_weight(theme::LABEL_WEIGHT)
        .text_size(design::typography::heading())
        .child(text.into())
}
pub fn setting(
    p: Palette,
    glyph: &str,
    name: impl Into<SharedString>,
    description: impl Into<SharedString>,
    control: impl IntoElement,
) -> Div {
    let description = description.into();
    div()
        .flex()
        .items_center()
        .gap_3()
        .py_3()
        .px_4()
        .min_h(px(62.))
        .child(icon(glyph, p.muted))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(name.into())
                .when(!description.is_empty(), |d| {
                    d.child(
                        div()
                            .text_color(p.muted)
                            .text_size(design::typography::caption())
                            .child(description),
                    )
                }),
        )
        .child(control)
}
pub fn detail(
    p: Palette,
    glyph: &str,
    tone: Hsla,
    label: impl Into<SharedString>,
    value: impl Into<SharedString>,
    sub: impl Into<SharedString>,
) -> Div {
    let label = label.into();
    let sub = sub.into();
    div()
        .flex()
        .items_center()
        .gap_3()
        .p_2()
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size_8()
                .rounded(design::radius::surface())
                .bg(tone.opacity(0.13))
                .child(icon(glyph, tone)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .when(!label.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(design::typography::detail())
                            .text_color(p.muted)
                            .child(label),
                    )
                })
                .child(value.into())
                .when(!sub.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(design::typography::caption())
                            .text_color(p.muted)
                            .child(sub),
                    )
                }),
        )
}
/// Confirmation uses the same window layer and motion as other ElegantUI dialogs.
pub fn confirm(
    title: SharedString,
    description: SharedString,
    action: SharedString,
    window: &mut Window,
    cx: &mut App,
    accept: impl Fn(&mut Window, &mut App) + 'static,
) {
    use crate::component::{Dialog, dismiss_dialog};
    let confirm = Rc::new(move |w: &mut Window, cx: &mut App| {
        dismiss_dialog(w, cx);
        accept(w, cx);
    });
    let enter = confirm.clone();
    Dialog::new(title, move |_, _| div().child(description.clone()))
        .width(px(412.))
        .footer(move |_, cx| {
            let p = Palette::current(cx);
            let confirm = confirm.clone();
            div()
                .flex()
                .gap(design::space::RELATED)
                .child(
                    crate::patterns::action("cancel", labels().cancel, p, false)
                        .min_w(px(96.))
                        .on_click(|_, w, cx| dismiss_dialog(w, cx)),
                )
                .child(
                    crate::patterns::action("ok", action.clone(), p, true)
                        .min_w(px(96.))
                        .on_click(move |_, w, cx| confirm(w, cx)),
                )
        })
        .on_enter(move |w, cx| enter(w, cx))
        .show(window, cx);
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Placement {
    Top,
    Side,
}
/// Reserve the selected font weight so a change never shifts adjacent tabs.
pub fn navigation(
    id: &'static str,
    items: &[(&'static str, &'static str, &'static str)],
    selected: usize,
    place: Placement,
    window: &mut Window,
    cx: &mut App,
    on_change: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = Palette::current(cx);
    let top = place == Placement::Top;
    let rtl = gpui_kit::base::LayoutDirection::global(cx).is_rtl();
    let gap = f32::from(design::navigation::GAP);
    let mut start = 0.;
    let mut target = 0.;
    let slots: Vec<_> = items
        .iter()
        .enumerate()
        .map(|(i, &(_, name, _))| {
            let span = if top {
                let run = theme::text_run(name, theme::LABEL_WEIGHT, cx);
                let width = window
                    .text_system()
                    .layout_line(name, design::typography::label(), &[run], None)
                    .width;
                f32::from(width.ceil() + design::navigation::INSET * 2.)
            } else {
                f32::from(design::navigation::ROW)
            };
            if i == selected {
                target = start + span / 2.;
            }
            start += span + gap;
            span
        })
        .collect();
    let offset = crate::motion::transition(
        (ElementId::from(id), "marker"),
        target,
        crate::design::timing::NAVIGATION,
        window,
        cx,
    );
    let change = Rc::new(on_change);
    let length = theme::dimension("navigationIndicatorWidth");
    let thickness = theme::dimension("navigationIndicatorHeight");
    Tabs::new(id)
        .debug_selector(|| format!("navigation-{id}"))
        .axis(if top {
            Axis::Horizontal
        } else {
            Axis::Vertical
        })
        .relative()
        .flex()
        .gap(px(gap))
        .flex_shrink_0()
        // Keep the logical order for Kit's roving focus and accessibility.
        .when(top, |d| d.flex_row_dir(cx).justify_flex_start())
        .when(!top, |d| d.flex_col().w(px(156.)))
        .children(
            items
                .iter()
                .enumerate()
                .map(|(index, &(key, label, glyph))| {
                    let change = change.clone();
                    let chosen = index == selected;
                    let hover = if chosen { p.hover_strong } else { p.hover };
                    let press = if chosen { p.hover_strong } else { p.press };
                    Tab::new(key)
                        .debug_selector(|| format!("navigation-{id}-{key}"))
                        .set_position(index + 1, items.len())
                        .selected(chosen)
                        .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                        .h(if top {
                            design::control_height(gpui_kit::component::Size::Medium)
                        } else {
                            design::navigation::ROW
                        })
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_shrink_0()
                        .rounded(design::radius::control())
                        .text_size(design::typography::label())
                        .line_height(theme::line_height())
                        .gap_2()
                        .when(top, |d| d.w(px(slots[index])))
                        .when(!top, |d| {
                            crate::icon_motion::action_icon(
                                d.relative()
                                    .flex_row_dir(cx)
                                    .justify_flex_start()
                                    .px(design::navigation::INSET),
                                glyph,
                                p.ink,
                                px(16.),
                                true,
                            )
                        })
                        .when(chosen && !top, |d| d.bg(p.hover_strong))
                        .when(chosen && top, |d| d.font_weight(theme::LABEL_WEIGHT))
                        .text_color(if chosen { p.ink } else { p.muted })
                        .hover(move |s| s.bg(hover).text_color(p.ink))
                        .active(move |s| s.bg(press))
                        .accessibility_label(label)
                        .child(label)
                        .on_click(move |_, w, cx| change(index, w, cx))
                }),
        )
        .when(selected < items.len(), |d| {
            d.child(
                div()
                    .debug_selector(|| format!("navigation-{id}-marker"))
                    .absolute()
                    .rounded(design::radius::INDICATOR)
                    .bg(p.accent)
                    .when(top, |d| {
                        let start = px(offset) - length / 2.;
                        let d = if rtl { d.right(start) } else { d.left(start) };
                        d.bottom(px(2.)).w(length).h(thickness)
                    })
                    .when(!top, |d| {
                        let d = if rtl { d.right_0() } else { d.left_0() };
                        d.top(px(offset) - length / 2.).h(length).w(thickness)
                    }),
            )
        })
}
pub fn page(
    id: impl Into<ElementId>,
    direction: f32,
    place: Placement,
    content: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let body = div()
        .relative()
        .flex()
        .flex_col()
        .size_full()
        .min_h_0()
        .min_w_0()
        .child(content);
    if cx.reduce_motion() || direction == 0. {
        return body.into_any_element();
    }
    PageEntrance {
        id: id.into(),
        body,
        direction,
        place,
    }
    .into_any_element()
}

#[derive(IntoElement)]
struct PageEntrance {
    id: ElementId,
    body: Div,
    direction: f32,
    place: Placement,
}

impl RenderOnce for PageEntrance {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = crate::motion::entrance(self.id, widgets::PAGE_ENTER, w, cx);
        let shift = (1. - theme::ease_enter(t)) * self.direction.signum();
        if self.place == Placement::Top {
            self.body.left(px(shift * 32.))
        } else {
            self.body.top(px(shift * 24.))
        }
    }
}
