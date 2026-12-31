//! Toolbar search.
use super::field::watch_field;
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::icon;
use crate::theme;

/// A single-line filter with a search glyph, optional shortcut hint and clear action.
/// Supply the placeholder here, leaving the InputState placeholder empty.
/// The host binds the shortcut so multiple fields can coexist.
#[derive(IntoElement)]
pub struct SearchField {
    state: Entity<InputState>,
    input: input::Input,
    event: Option<Callback<InputEvent>>,
    readonly: bool,
    placeholder: SharedString,
    label: Option<SharedString>,
    shortcut: Option<SharedString>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    clearable: bool,
    change: Option<Callback<SharedString>>,
}
token_options!(SearchField);
editing_options!(SearchField, input::Input);
impl SearchField {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            input: widgets::input(state),
            event: None,
            readonly: false,
            placeholder: labels().search.into(),
            label: None,
            shortcut: None,
            disabled: false,
            size: ControlSize::Medium,
            clearable: true,
            change: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = Some(text.into());
        self
    }
    /// Show this key combination only while empty, unfocused and wide enough.
    pub fn shortcut(mut self, keys: impl Into<SharedString>) -> Self {
        self.shortcut = Some(keys.into());
        self
    }
    pub fn clearable(mut self, enabled: bool) -> Self {
        self.clearable = enabled;
        self
    }
    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}

impl RenderOnce for SearchField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        watch_field(&self.state, self.change, w, cx);
        if let Some(event) = self.event {
            watch_event(
                &self.state,
                "input-events",
                move |e, w, cx| event(e, w, cx),
                w,
                cx,
            );
        }
        let id = ElementId::View(self.state.entity_id());
        let measured = w.use_keyed_state((id.clone(), "search-width"), cx, |_, _| px(0.));
        let width = *measured.read(cx);
        let p = Palette::current(cx);
        let state = self.state.read(cx);
        let focused = !self.disabled && state.focus_handle(cx).is_focused(w);
        let text = state.text();
        let empty = text.len() == 0;
        let filtering = !self.disabled && text.chars().any(|c| !c.is_whitespace());
        let (border, bg) = if filtering {
            (
                p.accent.opacity(0.55),
                theme::mix(p.control_face, p.accent, 0.09),
            )
        } else if focused {
            (p.stroke, p.layer_strong)
        } else {
            (p.stroke, p.control_face)
        };

        // Measure and paint from the same leading edge, including the icon.
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let border_width = design::border_width();
        let inset = design::space::inside(design::space::FIELD);
        let glyph = design::enlarged(design::glyph::DEFAULT);
        let left = inset * 2. + glyph;
        let trailing = design::space::scaled(design::space::CONTROL);
        let label = self.label.unwrap_or_else(|| self.placeholder.clone());
        let mut face = super::field::guard_ime(div(), &self.state)
            .relative()
            .size_full()
            .flex()
            .items_center()
            .rounded(design::radius::control())
            .border(crate::design::border_width())
            .border_color(border)
            .bg(bg)
            .when(!focused && !filtering, |d| {
                d.child(widgets::control_edge_for(
                    &p,
                    design::radius::control(),
                    design::border_width(),
                ))
            });

        if empty {
            let required = |s: &str| {
                theme::text_width(s, design::typography::body(), w, cx).ceil()
                    + left
                    + trailing
                    + border_width * 2.
            };
            let fit = required(&self.placeholder);
            let shortcut = self
                .shortcut
                .filter(|key| {
                    !focused && !self.disabled && !key.is_empty() && height(self.size) >= px(24.)
                })
                .map(|key| {
                    // Include both shortcut insets and the gap to the placeholder.
                    let space = theme::text_width(&key, design::typography::detail(), w, cx).ceil()
                        + design::space::scaled(design::space::ICON_TEXT) * 2.
                        + design::space::scaled(design::space::RELATED);
                    (key, space)
                })
                .filter(|(_, space)| width >= fit + *space);
            let shown = if width >= fit {
                Some(self.placeholder)
            } else if width >= required(labels().search) {
                Some(labels().search.into())
            } else {
                None
            };
            let right = shortcut
                .as_ref()
                .map_or(trailing, |(_, space)| trailing + *space);
            face = face
                .when_some(shown, |d, text| {
                    let (left, right) = if rtl { (right, left) } else { (left, right) };
                    d.child(
                        widgets::placeholder(text, left, right, &p).when(rtl, |d| d.justify_end()),
                    )
                })
                .when_some(shortcut, |d, (keys, _)| {
                    d.child(
                        div()
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .when_else(
                                rtl,
                                |d| d.left(design::space::inside(design::space::RELATED)),
                                |d| d.right(design::space::inside(design::space::RELATED)),
                            )
                            .flex()
                            .items_center()
                            .child(
                                div()
                                    .debug_selector(|| "search-shortcut".into())
                                    .px(design::space::inside(design::space::ICON_TEXT))
                                    .border(crate::design::border_width())
                                    .border_color(p.stroke_strong)
                                    .rounded(design::radius::inset())
                                    .text_size(design::typography::detail())
                                    .text_color(p.faint)
                                    .child(Text::new_inaccessible(keys)),
                            ),
                    )
                });
        }

        // Let the native text editor own the entire hit area, including the hint.
        let face = face.child(
            self.input
                .appearance(false)
                .disabled(self.disabled)
                .readonly(self.readonly)
                .cleanable(self.clearable && !self.readonly && !self.disabled)
                .h_full()
                .when_else(rtl, |d| d.pr(inset), |d| d.pl(inset))
                .gap(inset)
                .text_size(design::typography::body())
                .aria_label(label)
                .prefix(icon("SearchIcon", if filtering { p.accent } else { p.muted }).size(glyph)),
        );

        div()
            .id((id, "search-box"))
            .relative()
            .w_full()
            .h(height(self.size))
            .flex_shrink_0()
            .occlude()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(super::field::interactive(
                self.state.entity_id(),
                !self.disabled && !focused && !filtering,
                face,
            ))
            .when(filtering && !focused, |d| {
                d.child(
                    widgets::accent_edge(p.accent, px(1.)).debug_selector(|| "search-edge".into()),
                )
            })
            .child(super::field::focus_line(self.state.entity_id(), p.accent, focused).search())
            .child(
                canvas(
                    move |bounds, w, cx| {
                        if bounds.size.width != width {
                            w.defer(cx, move |_, cx| {
                                measured.update(cx, |last, cx| {
                                    if *last != bounds.size.width {
                                        *last = bounds.size.width;
                                        cx.notify();
                                    }
                                })
                            });
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
    }
}
