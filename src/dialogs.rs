//! Host-independent dialog bodies. Submitting emits data to the caller without performing OS operations.
use super::*;
use crate::design;
use crate::i18n::labels;
use gpui_kit::base::Button;
use gpui_kit::component::input::InputEvent;

#[cfg(feature = "models")]
pub use crate::domain::{Request, TaskForm};
/// Searchable installed-font list. Hover and selection use independent emphasis.
pub struct FontChooser {
    filter: Entity<InputState>,
    _watch: Subscription,
    names: Vec<SharedString>,
    shown: Vec<SharedString>,
    current: SharedString,
    role: Option<fonts::FontRole>,
    scroll: UniformListScrollHandle,
}
impl EventEmitter<SharedString> for FontChooser {}
impl FontChooser {
    pub fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::from_names(
            w.text_system().all_font_names(),
            theme::display_font(),
            None,
            w,
            cx,
        )
    }

    /// A picker for one typography role. The mono list contains only faces
    /// whose letters and digits have equal advance widths.
    pub fn for_role(role: fonts::FontRole, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let system = cx.text_system();
        let names = system
            .all_font_names()
            .into_iter()
            .filter(|name| fonts::supports_role(system, name, role))
            .collect();
        let current = match theme::chosen_font(role) {
            theme::Chosen::Applied(name) => name,
            _ => theme::theme_font(role),
        };
        Self::from_names(names, current, Some(role), w, cx)
    }

    fn from_names(
        mut names: Vec<String>,
        current: SharedString,
        role: Option<fonts::FontRole>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let filter = cx.new(|cx| InputState::new(w, cx));
        names.sort_by_cached_key(|s| search_fold::fold(s));
        names.dedup();
        let names = names
            .into_iter()
            .map(SharedString::from)
            .collect::<Vec<_>>();
        let watch = cx.subscribe(&filter, |view, field, e, cx| {
            if matches!(e, InputEvent::Change) {
                let term = search_fold::fold(&field.read(cx).value());
                view.shown = view
                    .names
                    .iter()
                    .filter(|name| search_fold::contains(name, &term))
                    .cloned()
                    .collect();
                view.scroll
                    .0
                    .borrow()
                    .base_handle
                    .set_offset(Point::default());
                cx.notify();
            }
        });
        let scroll = UniformListScrollHandle::new();
        if let Some(index) = names.iter().position(|name| name == &current) {
            scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        }
        Self {
            filter,
            _watch: watch,
            shown: names.clone(),
            names,
            current,
            role,
            scroll,
        }
    }
    fn choose(&mut self, name: SharedString, cx: &mut Context<Self>) {
        self.current = name.clone();
        cx.emit(name);
        cx.notify();
    }

    fn navigate(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.shown.is_empty() || event.keystroke.modifiers.modified() {
            return;
        }
        let current = self.shown.iter().position(|name| *name == self.current);
        let last = self.shown.len() - 1;
        let index = match event.keystroke.key.as_str() {
            "down" => current.map_or(0, |i| (i + 1).min(last)),
            "up" => current.map_or(last, |i| i.saturating_sub(1)),
            _ => return,
        };
        self.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        self.choose(self.shown[index].clone(), cx);
        cx.stop_propagation();
    }

    pub fn selected(&self) -> &str {
        &self.current
    }
}
impl Render for FontChooser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let owner = cx.weak_entity();
        let list = uniform_list("font-list", self.shown.len(), move |range, _, cx| {
            let Some(view) = owner.upgrade() else {
                return vec![];
            };
            let current = view.read(cx);
            range
                .map(|i| {
                    let name = current.shown[i].clone();
                    let selected = current.current == name;
                    let target = owner.clone();
                    Button::new(name.clone())
                        .line_height(theme::line_height())
                        .debug_selector(move || format!("font-row-{i}"))
                        .w_full()
                        .h(design::control_height(gpui_kit::component::Size::Medium))
                        .px(design::space::scaled(design::space::CONTROL))
                        .selected(selected)
                        .justify_start()
                        .map(|b| widgets::row_highlight(b, p, selected, None))
                        .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                        .child(div().truncate().child(name.clone()))
                        .on_click(move |_, _, cx| {
                            let _ = target.update(cx, |state, cx| {
                                state.choose(name.clone(), cx);
                            });
                        })
                })
                .collect()
        })
        .track_scroll(&self.scroll)
        .size_full();
        div()
            .capture_key_down(cx.listener(Self::navigate))
            .flex()
            .flex_col()
            .gap_3()
            .child(
                crate::component::SearchField::new(&self.filter).placeholder(labels().search_fonts),
            )
            .child(
                div()
                    .flex()
                    .gap_4()
                    .h(px(260.))
                    .child(layout::panel(p).w(px(248.)).when_else(
                        self.shown.is_empty(),
                        |d| d.p_3().child(labels().no_matches),
                        |d| {
                            d.child(list).child(scrollbar::scrollbar(
                                "font-bar",
                                &self.scroll.0.borrow().base_handle,
                                p.dark,
                            ))
                        },
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .child(div().truncate().child(self.current.clone()))
                            .child(
                                div()
                                    .font_family(self.current.clone())
                                    .text_size(design::typography::display())
                                    .child(labels().font_sample),
                            )
                            .child(
                                div()
                                    .font_family(self.current.clone())
                                    .text_size(design::typography::subheading())
                                    .child(if self.role == Some(fonts::FontRole::Mono) {
                                        "0O  1Il  !=  =>  { }  012345"
                                    } else {
                                        "ElegantUI 0123456789"
                                    }),
                            )
                            .child(div().text_color(p.muted).child(if self.role.is_some() {
                                labels().font_preview_apply
                            } else {
                                labels().font_preview
                            })),
                    ),
            )
    }
}

/// Copyable list of labelled values. Use inside an inspector, a report or a device sheet.
pub fn facts(p: Palette, rows: Vec<(SharedString, SharedString)>) -> Div {
    div()
        .flex()
        .flex_col()
        .children(rows.into_iter().map(|(key, text)| {
            let value = text.clone();
            div()
                .flex()
                .items_center()
                .gap_2()
                .py_2()
                .border_b_1()
                .border_color(p.stroke)
                .child(div().w(px(102.)).text_color(p.muted).child(key.clone()))
                .child(div().flex_1().min_w_0().child(text))
                .child(
                    Button::new(SharedString::from(format!("copy-{key}")))
                        .size_6()
                        .rounded(design::radius::control())
                        .accessibility_label(crate::i18n::interpolate(labels().copy_field, key))
                        .child(icon("CopyIcon", p.muted))
                        .tooltip(|w, cx| widgets::tooltip(labels().copy_value, w, cx))
                        .hover(move |s| s.bg(p.hover))
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(value.to_string()))
                        }),
                )
        }))
}
/// An icon, a short heading and wrapping text for an informational panel.
pub fn note(
    p: Palette,
    glyph: &str,
    title: impl Into<SharedString>,
    description: impl Into<SharedString>,
) -> Div {
    div()
        .flex()
        .items_start()
        .gap(design::space::CONTROL)
        .child(
            div()
                .size(px(32.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(design::radius::surface())
                .bg(p.accent.opacity(design::opacity::SELECTED))
                .child(icon(glyph, p.accent)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(design::space::COMPACT)
                .child(
                    div()
                        .font_weight(theme::LABEL_WEIGHT)
                        .text_size(design::typography::subtitle())
                        .text_color(p.ink)
                        .child(title.into()),
                )
                .child(
                    div()
                        .text_size(design::typography::body())
                        .text_color(p.muted)
                        .child(description.into()),
                ),
        )
}

/// Keep the secondary action at its natural width and the close button
/// aligned with the trailing edge. Place this row in `Panel::footer`.
pub fn info_actions<T: 'static>(
    ui: &Surface<T>,
    secondary: impl IntoElement,
    cx: &Context<Surface<T>>,
) -> Div {
    div()
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(design::space::RELATED)
        .child(secondary)
        .child(
            ui.btn("close-panel", labels().close, None, Tone::Accent)
                .min_w(px(96.))
                .on_click(cx.listener(|ui, _, w, cx| ui.dismiss_panel(w, cx))),
        )
}

/// A compact, keyboard-operable disclosure for additional dialog content.
pub fn details_toggle<T: 'static>(
    ui: &Surface<T>,
    id: impl Into<SharedString>,
    label: impl Into<SharedString>,
    expanded: bool,
) -> Button {
    ui.btn(id, label, None, Tone::Ghost)
        .aria_expanded(expanded)
        .text_color(ui.palette().accent)
        .child(widgets::DisclosureArrow(expanded))
}

/// Cancel/confirm row shared by action dialogs.
pub fn actions<T: 'static>(
    ui: &Surface<T>,
    label: impl Into<SharedString>,
    tone: Tone,
    confirm: impl Fn(&mut Surface<T>, &mut Window, &mut Context<Surface<T>>) + 'static,
    cx: &Context<Surface<T>>,
) -> Div {
    div()
        .flex()
        .justify_end()
        .gap_2()
        .child(
            ui.btn("cancel-panel", labels().cancel, None, Tone::Plain)
                .debug_selector(|| "cancel-panel".into())
                .min_w(px(96.))
                .on_click(cx.listener(|ui, _, w, cx| ui.dismiss_panel(w, cx))),
        )
        .child(
            ui.btn("confirm-panel", label, None, tone)
                .debug_selector(|| "confirm-panel".into())
                .min_w(px(96.))
                .on_click(cx.listener(move |ui, _, w, cx| confirm(ui, w, cx))),
        )
}
