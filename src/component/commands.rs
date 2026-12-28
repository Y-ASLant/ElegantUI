//! Time editing and primary actions with an anchored command menu.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;

pub use base::{HourCycle, TimeFieldEvent, TimeFieldState, TimePrecision, TimeSegment};

#[derive(IntoElement)]
pub struct TimeField {
    state: Entity<TimeFieldState>,
    invalid: bool,
    change: Option<Callback<TimeFieldEvent>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl TimeField {
    pub fn new(state: &Entity<TimeFieldState>) -> Self {
        Self {
            state: state.clone(),
            invalid: false,
            change: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn invalid(mut self, value: bool) -> Self {
        self.invalid = value;
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&TimeFieldEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for TimeField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let focused = !self.disabled && self.state.focus_handle(cx).is_focused(w);
        let h = height(self.size);
        let id = ElementId::View(self.state.entity_id());
        watch_event(
            &self.state,
            "time-events",
            move |event: &TimeFieldEvent, w, cx| {
                if let Some(f) = &self.change {
                    f(event, w, cx);
                }
            },
            w,
            cx,
        );
        let field = base::TimeField::new((id.clone(), "time"), &self.state)
            .disabled(self.disabled)
            .flex()
            .h_full()
            .items_center()
            .px(design::space::ICON_TEXT)
            .render_segment(move |segment, info, _, _| {
                segment
                    .px(design::space::inside(design::space::COMPACT))
                    .rounded(design::radius::inset())
                    .when(info.segment() == TimeSegment::Period, |d| {
                        d.ml(design::space::COMPACT)
                    })
                    .when(info.is_selected() && !info.is_disabled(), |d| {
                        d.bg(p.accent).text_color(p.on_accent)
                    })
                    .into_any_element()
            });
        div()
            .relative()
            .flex()
            .h(h)
            .flex_shrink_0()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(
                field::surface(p, focused)
                    .h_full()
                    .flex()
                    .items_center()
                    .when(self.invalid, |d| d.border_color(p.danger))
                    .text_size(design::typography::body())
                    .text_color(p.ink)
                    .line_height(theme::line_height())
                    .font_features(theme::tabular())
                    .child(field)
                    .map(|face| {
                        field::interactive(self.state.entity_id(), !self.disabled && !focused, face)
                    }),
            )
            .child(field::focus_line(
                self.state.entity_id(),
                if self.invalid { p.danger } else { p.accent },
                focused,
            ))
    }
}

type MenuBuilder =
    Box<dyn Fn(menu::PopupMenu, &mut Window, &mut Context<menu::PopupMenu>) -> menu::PopupMenu>;
/// Without on_click the entire Fluent button opens the menu. A primary action
/// makes it a split button. For Kit popups use button and dropdown_menu together.
/// The Kit builder supplies its own menu entries and activation callbacks.
#[derive(IntoElement)]
pub struct DropdownButton {
    custom: Option<GroupButton>,
    native_menu: Option<(Anchor, MenuBuilder)>,
    outline: bool,
    id: ElementId,
    menu_label: Option<SharedString>,
    text: SharedString,
    icon: Option<SharedString>,
    tone: Tone,
    items: Vec<MenuItem>,
    change: Option<Callback<SharedString>>,
    action: Option<Callback<ClickEvent>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl DropdownButton {
    /// Set the primary action for a Kit popup menu.
    pub fn button(mut self, button: GroupButton) -> Self {
        self.custom = Some(button);
        self
    }
    pub fn dropdown_menu(
        self,
        build: impl Fn(menu::PopupMenu, &mut Window, &mut Context<menu::PopupMenu>) -> menu::PopupMenu
        + 'static,
    ) -> Self {
        self.dropdown_menu_with_anchor(Anchor::TopRight, build)
    }
    pub fn dropdown_menu_with_anchor(
        mut self,
        anchor: impl Into<Anchor>,
        build: impl Fn(menu::PopupMenu, &mut Window, &mut Context<menu::PopupMenu>) -> menu::PopupMenu
        + 'static,
    ) -> Self {
        self.native_menu = Some((anchor.into(), Box::new(build)));
        self
    }
    pub fn outline(mut self) -> Self {
        self.outline = true;
        self
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            menu_label: None,
            native_menu: None,
            custom: None,
            outline: false,
            text: "".into(),
            icon: None,
            tone: Tone::Plain,
            items: vec![],
            change: None,
            action: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.text = text.into();
        self
    }
    pub fn icon(mut self, icon: impl Into<SharedString>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    pub fn menu_accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.menu_label = Some(label.into());
        self
    }
    pub fn variant(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.action = Some(Rc::new(f));
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for DropdownButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        if self.native_menu.is_some() || self.custom.is_some() {
            let primary = self.custom.or_else(|| {
                self.action.map(|f| {
                    GroupButton::new((self.id.clone(), "primary"))
                        .label(self.text.clone())
                        .when_some(self.icon, |b, name| b.icon(theme::glyph(&name)))
                        .on_click(move |e, w, cx| f(e, w, cx))
                })
            });
            return button::DropdownButton::new(self.id)
                .when_some(primary, |d, b| d.button(b))
                .when_some(self.native_menu, |d, (anchor, build)| {
                    d.dropdown_menu_with_anchor(anchor, build)
                })
                .menu_accessibility_label(self.menu_label.unwrap_or(self.text))
                .with_size(self.size)
                .disabled(self.disabled)
                .when(self.outline, |d| d.outline())
                .into_any_element();
        }
        let button_id = self.id.clone();
        let split = self.action.is_some();
        let unavailable = self.disabled || self.items.is_empty();
        let at = Rc::new(std::cell::Cell::new(Point::default()));
        let anchor = at.clone();
        let show = Rc::new(move |w: &mut Window, cx: &mut App| {
            let change = self.change.clone();
            Menu::new(self.items.clone())
                .on_change(move |key, w, cx| {
                    if let Some(f) = &change {
                        f(key, w, cx);
                    }
                })
                .show_at(at.get(), w, cx);
        });
        let keyboard = show.clone();
        let name = self
            .menu_label
            .unwrap_or_else(|| crate::i18n::interpolate(labels().options_for, &self.text).into());
        let has_icon = self.icon.is_some();
        let button = Button::new((self.id.clone(), "action"))
            .label(self.text)
            .when(self.outline, |b| b.outline())
            .variant(self.tone)
            .with_size(self.size)
            .disabled(self.disabled || (!split && unavailable))
            .when_some(self.icon, |b, g| b.icon(g));
        let trigger = div()
            .id(self.id)
            .flex()
            .items_center()
            .relative()
            .child(
                canvas(
                    move |bounds, _, _| anchor.set(point(bounds.left(), bounds.bottom() + px(4.))),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .when(!unavailable, |d| {
                d.on_key_down(move |event, w, cx| {
                    if event.keystroke.key == "down" && !event.is_held {
                        keyboard(w, cx);
                        cx.stop_propagation();
                    }
                })
            });
        if let Some(action) = self.action {
            trigger
                .child(
                    button
                        .on_click(move |e, w, cx| action(e, w, cx))
                        .render_button(w, cx)
                        .rounded_r_none()
                        .border_r(px(0.)),
                )
                .child(
                    Button::new((button_id, "open"))
                        .icon("ChevronDown")
                        .when(self.outline, |b| b.outline())
                        .icon_size(px(12.))
                        .accessibility_label(name)
                        .with_size(self.size)
                        .disabled(unavailable)
                        .variant(self.tone)
                        .on_click(move |_, w, cx| show(w, cx))
                        .render_button(w, cx)
                        .w(height(self.size))
                        .px_0()
                        .rounded_l_none()
                        .border_l(design::border_width())
                        .border_color(p.stroke),
                )
        } else {
            trigger.child(
                button
                    .on_click(move |_, w, cx| show(w, cx))
                    .render_button(w, cx)
                    .map(|b| {
                        if has_icon {
                            b.child(theme::glyph("ChevronDown").size(design::glyph::SMALL))
                        } else {
                            let ink = match self.tone {
                                Tone::Plain | Tone::Ghost => p.ink,
                                Tone::Accent => p.on_accent,
                                Tone::Danger => p.on_danger,
                            };
                            crate::icon_motion::action_icon(
                                b,
                                "ChevronDown",
                                ink,
                                px(12.),
                                !unavailable,
                            )
                        }
                    }),
            )
        }
        .into_any_element()
    }
}
