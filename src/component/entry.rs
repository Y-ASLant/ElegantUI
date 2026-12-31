//! Text editing and filtering stay in GPUI Kit entities owned by the caller.
use super::*;
use crate::design;
use crate::i18n::labels;
use gpui_kit::component::{
    combobox as kit_combo, input as kit_input, searchable_list::SearchableListItem,
};
pub use gpui_kit::component::{input::TextareaState, searchable_list::SearchableVec};

#[derive(IntoElement)]
pub struct Textarea {
    appearance: bool,
    bordered: bool,
    state: Entity<TextareaState>,
    input: kit_input::Textarea,
    event: Option<Callback<InputEvent>>,
    label: Option<SharedString>,
    placeholder: SharedString,
    readonly: bool,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
    change: Option<Callback<SharedString>>,
}
token_options!(Textarea);
editing_options!(Textarea, kit_input::Textarea);
impl Textarea {
    pub fn appearance(mut self, visible: bool) -> Self {
        self.appearance = visible;
        self
    }
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
    pub fn h(mut self, height: impl Into<DefiniteLength>) -> Self {
        self.input = self.input.h(height);
        self
    }

    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            input: kit_input::Textarea::new(state),
            appearance: true,
            bordered: true,
            event: None,
            label: None,
            placeholder: "".into(),
            readonly: false,
            disabled: false,
            size: ControlSize::Medium,
            change: None,
        }
    }
    pub fn label(mut self, name: impl Into<SharedString>) -> Self {
        self.label = Some(name.into());
        self
    }
    pub fn placeholder(mut self, value: impl Into<SharedString>) -> Self {
        self.placeholder = value.into();
        self
    }
    pub fn readonly(mut self, value: bool) -> Self {
        self.readonly = value;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Textarea {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        field::watch_field(&self.state, self.change, w, cx);
        if let Some(event) = self.event {
            watch_event(
                &self.state,
                "input-events",
                move |e, w, cx| event(e, w, cx),
                w,
                cx,
            );
        }
        let p = Palette::current(cx);
        let state = self.state.read(cx);
        let focused = !self.disabled && state.focus_handle(cx).is_focused(w);
        let pad = (height(self.size) * 0.2).clamp(px(4.), px(10.));
        let inset = design::space::scaled(design::space::FIELD);
        let label = self.label.unwrap_or_else(|| self.placeholder.clone());
        field::guard_ime(div(), &self.state)
            .relative()
            .w_full()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(
                field::frame_surface(p, focused, self.appearance, self.bordered)
                    .w_full()
                    .text_color(p.ink)
                    .when(
                        state.text().len() == 0 && !self.placeholder.is_empty(),
                        |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .left(inset)
                                    .right(inset)
                                    .top(pad)
                                    .when(base::LayoutDirection::global(cx).is_rtl(), |d| {
                                        d.text_right()
                                    })
                                    .text_size(design::typography::body())
                                    .text_color(p.faint)
                                    .line_height(rems(1.25))
                                    .truncate()
                                    .child(Text::new_inaccessible(self.placeholder)),
                            )
                        },
                    )
                    .child(
                        self.input
                            .appearance(false)
                            .bordered(false)
                            .disabled(self.disabled)
                            .readonly(self.readonly)
                            .aria_label(label)
                            .with_size(self.size)
                            .px(inset)
                            .py(pad)
                            .text_size(design::typography::body())
                            .line_height(rems(1.25)),
                    )
                    .map(|face| {
                        field::interactive(
                            self.state.entity_id(),
                            self.appearance && self.bordered && !self.disabled && !focused,
                            face,
                        )
                    }),
            )
            .child(field::focus_line(
                self.state.entity_id(),
                p.accent,
                focused && self.appearance,
            ))
    }
}

/// Local searchable items carry a stable value even if the label is translated.
#[derive(Clone)]
pub struct ComboItem {
    key: SharedString,
    label: SharedString,
    trailing: Option<SharedString>,
}
impl ComboItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            trailing: None,
        }
    }

    /// Secondary text at the end of the option row, excluded from the trigger and search.
    pub fn trailing(mut self, text: impl Into<SharedString>) -> Self {
        self.trailing = Some(text.into());
        self
    }

    fn row(&self, label: impl IntoElement, w: &Window, cx: &App) -> AnyElement {
        let Some(detail) = &self.trailing else {
            return label.into_any_element();
        };
        div()
            .flex()
            .items_center()
            // The Kit row wraps the label at its intrinsic width. Give it a
            // preferred width, then let the popup constrain it beside the check.
            .w(w.viewport_size().width)
            .max_w_full()
            .min_w_0()
            .gap(design::space::RELATED)
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(design::typography::caption())
                    .text_color(Palette::current(cx).muted)
                    .child(detail.clone()),
            )
            .into_any_element()
    }
}
impl SearchableListItem for ComboItem {
    type Value = SharedString;
    fn title(&self) -> SharedString {
        self.label.clone()
    }
    fn render(&self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.row(self.label.clone(), w, cx)
    }

    fn render_highlighted(&self, query: &str, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let label = self
            .label
            .render_highlighted(query, w, cx)
            .into_any_element();
        self.row(label, w, cx)
    }

    fn value(&self) -> &Self::Value {
        &self.key
    }
    fn matches(&self, query: &str) -> bool {
        let query = query.trim().to_lowercase();
        self.label.to_lowercase().contains(&query) || self.key.to_lowercase().contains(&query)
    }
}
pub type ComboboxState = kit_combo::ComboboxState<SearchableVec<ComboItem>>;
pub type ComboboxEvent = kit_combo::ComboboxEvent<SearchableVec<ComboItem>>;

type ComboTrigger = Box<
    dyn Fn(
        &kit_combo::ComboboxTriggerContext<'_, SearchableVec<ComboItem>>,
        &mut Window,
        &mut App,
    ) -> AnyElement,
>;
#[derive(IntoElement)]
pub struct Combobox {
    appearance: bool,
    custom_empty: bool,
    trigger: Option<ComboTrigger>,
    state: Entity<ComboboxState>,
    inner: kit_combo::Combobox<SearchableVec<ComboItem>>,
    icon: Option<SharedString>,
    clearable: bool,
    placeholder: SharedString,
    search: SharedString,
    empty: SharedString,
    open_change: Option<Callback<bool>>,
    menu_max_h: Pixels,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
    change: Option<Callback<[SharedString]>>,
}
impl Combobox {
    /// Let the Kit delegate measure each option at its natural height.
    pub fn variable_item_height(mut self, variable: bool) -> Self {
        self.inner = self.inner.variable_item_height(variable);
        self
    }
    pub fn appearance(mut self, visible: bool) -> Self {
        self.appearance = visible;
        self
    }
    pub fn cleanable(self, enabled: bool) -> Self {
        self.clearable(enabled)
    }
    pub fn empty<E: IntoElement + 'static>(
        mut self,
        draw: impl Fn(&mut Window, &App) -> E + 'static,
    ) -> Self {
        self.custom_empty = true;
        self.inner = self.inner.empty(draw);
        self
    }
    /// A custom trigger owns all of its contents, including any clear action.
    pub fn render_trigger<E: IntoElement + 'static>(
        mut self,
        draw: impl Fn(
            &kit_combo::ComboboxTriggerContext<'_, SearchableVec<ComboItem>>,
            &mut Window,
            &mut App,
        ) -> E
        + 'static,
    ) -> Self {
        self.trigger = Some(Box::new(move |t, w, cx| draw(t, w, cx).into_any_element()));
        self
    }

    /// Create once in cx.new. Search uses both the display label and the stable key.
    pub fn state(
        items: impl IntoIterator<Item = ComboItem>,
        w: &mut Window,
        cx: &mut Context<ComboboxState>,
    ) -> ComboboxState {
        ComboboxState::new(
            SearchableVec::new(items.into_iter().collect::<Vec<_>>()),
            Vec::new(),
            w,
            cx,
        )
        .searchable(true)
    }
    pub fn new(state: &Entity<ComboboxState>) -> Self {
        Self {
            state: state.clone(),
            appearance: true,
            custom_empty: false,
            trigger: None,
            inner: kit_combo::Combobox::new(state).highlight_matches(true),
            icon: None,
            clearable: false,
            placeholder: labels().select.into(),
            search: labels().search_options.into(),
            empty: labels().no_options.into(),
            open_change: None,
            menu_max_h: px(256.),
            size: ControlSize::Medium,
            disabled: false,
            change: None,
        }
    }
    pub fn placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn search_placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.search = text.into();
        self
    }
    /// Called once per popup transition, including keyboard opening and dismissal.
    pub fn on_open_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.open_change = Some(Rc::new(f));
        self
    }
    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty = text.into();
        self.custom_empty = false;
        self
    }
    pub fn menu_max_h(mut self, height: Pixels) -> Self {
        self.menu_max_h = height;
        self
    }
    pub fn menu_width(mut self, width: impl Into<Length>) -> Self {
        self.inner = self.inner.menu_width(width);
        self
    }
    pub fn highlight_matches(mut self, enabled: bool) -> Self {
        self.inner = self.inner.highlight_matches(enabled);
        self
    }
    pub fn check_icon(mut self, name: &str) -> Self {
        self.inner = self.inner.check_icon(crate::theme::glyph(name));
        self
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }
    pub fn footer<E: IntoElement + 'static>(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.inner = self.inner.footer(build);
        self
    }
    /// Show a clear action when a selection exists. Clearing emits an empty key slice.
    pub fn clearable(mut self, enabled: bool) -> Self {
        self.clearable = enabled;
        self
    }
    /// Receives committed item keys. In single-selection mode this slice has at most one value.
    pub fn on_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Combobox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        watch_event(
            &self.state,
            "combobox-events",
            move |ev: &ComboboxEvent, w, cx| {
                if let ComboboxEvent::Change(keys) = ev
                    && let Some(f) = &self.change
                {
                    f(keys, w, cx);
                }
            },
            w,
            cx,
        );
        let h = height(self.size);
        let state_id = self.state.entity_id();
        let owner = self.state.downgrade();
        div().w_full().h(h).child(
            self.inner
                .placeholder(self.placeholder)
                .search_placeholder(self.search)
                .disabled(self.disabled)
                .when(!self.custom_empty, |inner| {
                    inner.empty(move |_, cx| {
                        div()
                            .py_3()
                            .text_center()
                            .text_size(design::typography::body())
                            .text_color(Palette::current(cx).muted)
                            .child(self.empty.clone())
                    })
                })
                .appearance(false)
                .p_0()
                .border_0()
                .h(h)
                .menu_max_h(self.menu_max_h)
                .render_trigger(move |trigger, w, cx| {
                    if let Some(callback) = &self.open_change {
                        let last =
                            w.use_keyed_state("combo-open", cx, |_, _| std::cell::Cell::new(false));
                        let open = trigger.is_open();
                        if last.read(cx).replace(open) != open {
                            // Kit renders the trigger while holding the state entity. Release
                            // that borrow before the owner replaces items or clears the query.
                            let callback = callback.clone();
                            w.defer(cx, move |w, cx| callback(&open, w, cx));
                        }
                    }
                    if let Some(draw) = &self.trigger {
                        return draw(trigger, w, cx);
                    }
                    let selection = trigger.selection();
                    let title = match selection {
                        [] => trigger.placeholder().cloned().unwrap_or_default(),
                        [(_, item)] => item.title(),
                        [(_, first), ..] => {
                            format!("{}  +{}", first.label, selection.len() - 1).into()
                        }
                    };
                    div()
                        .relative()
                        .w_full()
                        .h(h)
                        .flex()
                        .items_center()
                        .gap(design::space::scaled(design::space::FIELD))
                        .pl(design::space::inside(design::space::CONTROL))
                        .pr(design::space::scaled(design::space::FIELD))
                        .rounded(design::radius::control())
                        .border(design::border_width())
                        .border_color(if trigger.is_open() {
                            p.accent
                        } else {
                            p.stroke
                        })
                        .bg(if trigger.is_open() {
                            p.control_hover
                        } else {
                            p.control_face
                        })
                        .when(!self.appearance, |d| d.bg(transparent_black()).border_0())
                        .when(trigger.is_disabled(), |d| {
                            d.opacity(design::opacity::DISABLED)
                        })
                        .when(self.appearance && !trigger.is_open(), |d| {
                            d.child(widgets::control_edge(&p))
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(design::typography::body())
                                .text_color(if selection.is_empty() { p.faint } else { p.ink })
                                .child(title),
                        )
                        .when_else(
                            self.clearable && !selection.is_empty(),
                            |d| {
                                let owner = owner.clone();
                                d.child(
                                    Button::new("clear-combobox")
                                        .icon("DismissIcon")
                                        .variant(Tone::Ghost)
                                        .accessibility_label(labels().clear_selection)
                                        .xsmall()
                                        .disabled(trigger.is_disabled())
                                        .on_click(move |_, _, cx| {
                                            cx.stop_propagation();
                                            let _ = owner.update(cx, |s, cx| s.clear_selection(cx));
                                        }),
                                )
                            },
                            |d| match &self.icon {
                                Some(icon) => {
                                    d.child(crate::icon(icon, p.muted).size(design::glyph::SMALL))
                                }
                                None => d.child(widgets::DisclosureArrow(trigger.is_open())),
                            },
                        )
                        .map(|face| {
                            field::interactive(
                                state_id,
                                self.appearance && !trigger.is_disabled() && !trigger.is_open(),
                                face,
                            )
                        })
                        .into_any_element()
                }),
        )
    }
}
