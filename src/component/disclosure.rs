//! Controlled disclosures and page navigation. The model owns the selection.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;

/// Both disclosures use the same quarter-turn and settle on a native glyph.
pub(super) fn chevron(
    id: ElementId,
    open: bool,
    p: Palette,
    w: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let t = crate::motion::transition(
        (id, "disclosure-turn"),
        f32::from(open),
        crate::design::timing::CONTROL,
        w,
        cx,
    );
    if t >= 1. {
        crate::icon("ChevronDown", p.muted).size(design::glyph::SMALL)
    } else {
        crate::icon("ChevronRight", p.muted)
            .size(design::glyph::SMALL)
            .when(t > 0., |icon| {
                icon.rotate(radians(t * std::f32::consts::FRAC_PI_2))
            })
    }
}

/// The cell supplies the identity, so a virtual row can be reordered safely.
#[derive(IntoElement)]
pub(crate) struct RowChevron(pub bool);
impl RenderOnce for RowChevron {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        chevron("row-chevron".into(), self.0, Palette::current(cx), w, cx)
    }
}

pub struct AccordionItem {
    glyph: Option<SharedString>,
    key: SharedString,
    label: SharedString,
    body: AnyElement,
    pub(super) disabled: bool,
}
impl AccordionItem {
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Self {
        Self {
            key: key.into(),
            glyph: None,
            label: label.into(),
            body: body.into_any_element(),
            disabled: false,
        }
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.glyph = Some(name.into());
        self
    }
    pub fn disabled(self, value: bool) -> Self {
        Disableable::disabled(self, value)
    }
}

/// Stable keys survive changes in order or translation. One panel may be open by default.
#[derive(IntoElement)]
pub struct Accordion {
    bordered: bool,
    id: ElementId,
    items: Vec<AccordionItem>,
    expanded: Vec<SharedString>,
    multiple: bool,
    change: Option<Callback<[SharedString]>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl Accordion {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            bordered: true,
            expanded: vec![],
            multiple: false,
            change: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    /// Append items in their display order, preserving their stable keys.
    pub fn items(mut self, items: impl IntoIterator<Item = AccordionItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn item(mut self, item: AccordionItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }
    pub fn expanded(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.expanded = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn on_change(
        mut self,
        change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(change));
        self
    }
}
impl RenderOnce for Accordion {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let multiple = self.multiple;
        let mut keys = Vec::new();
        for key in self.expanded {
            if !keys.contains(&key) && self.items.iter().any(|item| item.key == key) {
                keys.push(key);
                if !multiple {
                    break;
                }
            }
        }
        let keys = Rc::new(keys);
        let radius = design::radius::group();
        let trigger_radius = design::radius::nested(radius, design::border_width());
        let mut group = base::Accordion::new(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .rounded(radius)
            .when(self.bordered, |d| d.border(design::border_width()))
            .border_color(p.stroke)
            .bg(p.layer)
            .overflow_hidden();
        for (index, item) in self.items.into_iter().enumerate() {
            let key = item.key;
            let id = ElementId::from((self.id.clone(), key.clone()));
            let active = keys.contains(&key);
            let disabled = self.disabled || item.disabled;
            let change = self.change.clone();
            let current = keys.clone();
            let focus = w
                .use_keyed_state((id.clone(), "accordion-focus"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone()
                .tab_stop(!disabled);
            let selector = key.clone();
            let trigger = base::AccordionTrigger::new(id.clone())
                .debug_selector(move || format!("accordion-{selector}"))
                .track_focus(&focus)
                .aria_label(item.label.clone())
                // The panel clips descendants during expansion. Reserve an
                // inset focus stroke so tabbing never moves or clips the label.
                .border_1()
                .border_color(transparent_black())
                .rounded(trigger_radius)
                .when(active, |b| b.font_weight(theme::LABEL_WEIGHT))
                .w_full()
                .h(height(self.size))
                .flex()
                .items_center()
                .px(
                    (design::space::scaled(design::space::FIELD) - design::space::HAIRLINE)
                        .max(px(0.)),
                )
                .gap(crate::design::space::scaled(design::space::RELATED))
                .text_color(p.ink)
                .text_size(design::typography::body())
                .line_height(theme::line_height())
                .when_else(
                    disabled,
                    |b| b.opacity(design::opacity::DISABLED),
                    |b| {
                        b.hover(move |s| s.bg(p.hover))
                            .active(move |s| s.bg(p.press))
                            .focus_visible(move |s| s.bg(p.hover_strong).border_color(p.ink))
                    },
                )
                .when_some(item.glyph, |d, name| {
                    d.child(crate::icon(&name, p.muted).size(design::glyph::DEFAULT))
                })
                .child(div().flex_1().min_w_0().truncate().child(item.label))
                .child(chevron(id.clone(), active, p, w, cx))
                .on_change(move |open, _, w, cx| {
                    let mut next = if multiple {
                        current.as_ref().clone()
                    } else {
                        Vec::new()
                    };
                    next.retain(|k| k != &key);
                    if open {
                        next.push(key.clone());
                    }
                    if let Some(f) = &change {
                        f(&next, w, cx);
                    }
                });
            let content = base::AccordionPanel::new()
                .id((id.clone(), "region"))
                .open(true)
                .px(crate::design::space::scaled(design::space::FIELD))
                .pb(crate::design::space::scaled(design::space::RELATED))
                .text_color(p.muted)
                .text_size(design::typography::body())
                .child(item.body);
            let panel = crate::settings::folding(
                format!("accordion-{id}").into(),
                active,
                0,
                0.,
                content.into_any_element(),
                w,
                cx,
            );
            group = group.child(
                base::AccordionItem::new()
                    .open(active)
                    .disabled(disabled)
                    .flex()
                    .flex_col()
                    .flex_shrink_0()
                    .when(index > 0, |d| d.border_t_1().border_color(p.stroke))
                    .header(base::AccordionHeader::new(trigger).id((id, "header")))
                    .children(panel),
            );
        }
        group
    }
}

/// Pages are one-based. Selecting an ellipsis jumps across the hidden range.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    state: base::PaginationState,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Pagination {
    pub fn new(id: impl Into<ElementId>, page: usize, total: usize) -> Self {
        Self {
            id: id.into(),
            state: base::PaginationState::new(page, total),
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn visible_pages(mut self, count: usize) -> Self {
        self.state = self.state.visible_pages(count);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.state = self.state.on_change(move |page, w, cx| f(&page, w, cx));
        self
    }
}
impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let state = self.state.disabled(self.disabled);
        let h = height(self.size);
        let button =
            |id: ElementId, page: Option<usize>, label: String, child: Option<AnyElement>| {
                let current = page == Some(state.current_page());
                let state = state.clone();
                base::Button::new(id)
                    .accessibility_label(label)
                    .selected(current)
                    .disabled(self.disabled || page.is_none())
                    .aria_selected(current)
                    .min_w(h)
                    .px(crate::design::space::scaled(design::space::COMPACT))
                    .h(h)
                    .rounded(design::radius::control())
                    .flex_shrink_0()
                    .text_size(design::typography::body())
                    .line_height(theme::line_height())
                    .text_color(if current { p.on_accent } else { p.ink })
                    .when(page.is_none(), |b| b.opacity(design::opacity::DISABLED))
                    .when(current, |b| b.bg(p.accent))
                    .when(!current && !self.disabled && page.is_some(), |b| {
                        b.hover(move |s| s.bg(p.hover))
                            .active(move |s| s.bg(p.press))
                    })
                    .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                    .children(child)
                    .on_click(move |_, w, cx| {
                        if let Some(n) = page {
                            state.request_page(n, w, cx)
                        }
                    })
            };
        let arrow = |back: bool| {
            let (name, label, target) = if back {
                ("ChevronLeft", labels().previous_page, state.previous_page())
            } else {
                ("ChevronRight", labels().next_page, state.next_page())
            };
            crate::icon_motion::action_icon(
                button(name.into(), target, label.into(), None).relative(),
                name,
                p.ink,
                px(14.),
                !self.disabled && target.is_some(),
            )
        };
        base::Pagination::new(self.id, state.clone())
            .accessibility_label(labels().pagination)
            .flex()
            .gap(crate::design::space::scaled(design::space::TIGHT))
            .items_center()
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .child(arrow(true))
            .children(state.items().into_iter().map(|item| match item {
                base::PaginationItem::Page(n) => button(
                    ("page", n).into(),
                    Some(n),
                    crate::i18n::interpolate(labels().page, n),
                    Some(div().child(n.to_string()).into_any_element()),
                ),
                base::PaginationItem::Ellipsis(r) => {
                    let n = r.start + r.len() / 2;
                    button(
                        ("jump", n).into(),
                        Some(n),
                        crate::i18n::interpolate(labels().go_to_page, n),
                        Some(div().child("…").into_any_element()),
                    )
                }
            }))
            .child(arrow(false))
    }
}
