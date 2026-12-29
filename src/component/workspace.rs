//! Navigation and panel composition built on GPUI Kit's layout machinery.
use super::*;
use crate::design::{self, navigation as nav};
use crate::theme;
pub use base::{ResizablePanel, ResizableState, resizable_panel};
use gpui_kit::component::Collapsible as KitCollapsible;
use gpui_kit::component::sidebar as kit_sidebar;
use std::cell::Cell;

pub struct SidebarItem {
    key: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    children: Vec<SidebarItem>,
    expanded: bool,
    pub(super) disabled: bool,
}
impl SidebarItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            children: vec![],
            expanded: false,
            disabled: false,
        }
    }
    pub fn icon(mut self, glyph: impl Into<SharedString>) -> Self {
        self.icon = Some(glyph.into());
        self
    }
    pub fn child(mut self, item: SidebarItem) -> Self {
        self.children.push(item);
        self
    }
    pub fn default_open(mut self, value: bool) -> Self {
        self.expanded = value;
        self
    }
    pub fn disabled(self, value: bool) -> Self {
        Disableable::disabled(self, value)
    }
    fn contains(&self, key: &SharedString) -> bool {
        self.key == *key || self.children.iter().any(|child| child.contains(key))
    }

    fn build(
        self,
        style: &MenuStyle,
        w: &mut Window,
        cx: &mut App,
    ) -> kit_sidebar::SidebarMenuItem {
        let selected_child = style
            .selected
            .as_ref()
            .is_some_and(|key| self.children.iter().any(|child| child.contains(key)));
        let active =
            style.selected.as_ref() == Some(&self.key) || (style.collapsed && selected_child);
        let key = self.key;
        let t = crate::motion::transition(
            (ElementId::Name(key.clone()), "sidebar-selection"),
            f32::from(active),
            design::timing::CONTROL,
            w,
            cx,
        );
        let color = theme::mix(style.palette.muted, style.palette.ink, t);
        let icon = self.icon.as_deref().unwrap_or("DocumentIcon");
        let children = self
            .children
            .into_iter()
            .map(|child| child.build(style, w, cx));
        kit_sidebar::SidebarMenuItem::new(self.label)
            .id(key.clone())
            .icon(crate::icon(icon, color).size(design::glyph::DEFAULT))
            .active(active)
            .disable(self.disabled)
            // Kit remounts the menu when it changes between icons and labels.
            // Reveal a selected descendant without forcing open rows on every render.
            .default_open(self.expanded || selected_child)
            .click_to_toggle(true)
            .rounded(design::radius::control())
            .py_0()
            .px(if style.collapsed { px(0.) } else { nav::INSET })
            .gap_x(nav::INSET)
            .min_h(style.height)
            .max_h(style.height)
            .label_style(
                StyleRefinement::default()
                    .text_size(design::typography::label())
                    .font_weight(FontWeight::NORMAL)
                    .text_color(color),
            )
            .when(active && !style.collapsed, |item| {
                // The suffix is inside Kit's clipped label column. Measure
                // here and paint at menu level so nested rows keep their indent.
                let anchor = style.anchor.clone();
                item.suffix(move |_, _| {
                    let anchor = anchor.clone();
                    canvas(
                        move |bounds, _, _| anchor.set(Some(bounds)),
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0()
                })
            })
            .when(self.disabled, |d| d.opacity(design::opacity::DISABLED))
            .children(children)
            .when_some(style.change.clone(), |d, f| {
                d.on_click(move |_, w, cx| f(&key, w, cx))
            })
    }
}

type Anchor = Rc<Cell<Option<Bounds<Pixels>>>>;

struct MenuStyle {
    selected: Option<SharedString>,
    change: Option<Callback<SharedString>>,
    palette: Palette,
    height: Pixels,
    collapsed: bool,
    anchor: Anchor,
}

/// Preserve Kit's tree, keyboard focus, tooltips and submenu state. The
/// indicator is a non-interactive overlay in the menu's own scroll space.
#[derive(Clone)]
struct Menu {
    inner: kit_sidebar::SidebarMenu,
    anchor: Anchor,
    collapsed_row: Option<usize>,
    height: Pixels,
    accent: Hsla,
}

impl KitCollapsible for Menu {
    fn is_collapsed(&self) -> bool {
        self.inner.is_collapsed()
    }
    fn collapsed(mut self, collapsed: bool) -> Self {
        self.inner = self.inner.collapsed(collapsed);
        self
    }
}

impl kit_sidebar::SidebarItem for Menu {
    fn render(self, id: impl Into<ElementId>, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let collapsed = self.is_collapsed();
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        let menu = kit_sidebar::SidebarItem::render(self.inner, id, w, cx);
        let marker = canvas(
            |_, _, _| {},
            move |bounds, _, w, cx| {
                let (edge, center) = if collapsed {
                    // In icon mode Kit hides all child rows and suffixes.
                    let Some(index) = self.collapsed_row else {
                        return;
                    };
                    let edge = if rtl { bounds.right() } else { bounds.left() };
                    (
                        edge,
                        bounds.top() + (self.height + nav::GAP) * index + self.height / 2.,
                    )
                } else {
                    let Some(label) = self.anchor.get() else {
                        return;
                    };
                    let offset = nav::INSET * 2. + design::glyph::DEFAULT;
                    let edge = if rtl {
                        label.right() + offset
                    } else {
                        label.left() - offset
                    };
                    (edge, label.center().y)
                };
                let x = if rtl { edge - nav::MARK_WIDTH } else { edge };
                let target = point(x, center - nav::MARK_HEIGHT / 2.) - bounds.origin;
                let origin = crate::motion::transition(
                    "sidebar-mark-position",
                    target,
                    design::timing::NAVIGATION,
                    w,
                    cx,
                );
                let rect = Bounds::new(
                    bounds.origin + origin,
                    size(nav::MARK_WIDTH, nav::MARK_HEIGHT),
                );
                w.paint_quad(fill(rect, self.accent).corner_radii(nav::MARK_WIDTH / 2.));
            },
        )
        .absolute()
        .inset_0();
        div().relative().w_full().child(menu).child(marker)
    }
}

#[derive(IntoElement)]
pub struct Sidebar {
    side: Side,
    collapsible: kit_sidebar::SidebarCollapsible,
    id: ElementId,
    width: Pixels,
    items: Vec<SidebarItem>,
    selected: Option<SharedString>,
    collapsed: bool,
    change: Option<Callback<SharedString>>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    pub(super) size: ControlSize,
}
impl Sidebar {
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }
    pub fn collapsible(mut self, mode: impl Into<kit_sidebar::SidebarCollapsible>) -> Self {
        self.collapsible = mode.into();
        self
    }
    pub fn child(self, item: SidebarItem) -> Self {
        self.item(item)
    }
    pub fn children(self, items: impl IntoIterator<Item = SidebarItem>) -> Self {
        self.items(items)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: vec![],
            width: px(196.),
            side: Side::Left,
            collapsible: Default::default(),
            selected: None,
            collapsed: false,
            change: None,
            header: None,
            footer: None,
            size: ControlSize::Medium,
        }
    }
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = width.max(px(64.));
        self
    }
    /// Append items in their display order, preserving their stable keys.
    pub fn items(mut self, items: impl IntoIterator<Item = SidebarItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn item(mut self, item: SidebarItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = Some(key.into());
        self
    }
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }
    pub fn header(mut self, child: impl IntoElement) -> Self {
        self.header = Some(child.into_any_element());
        self
    }
    pub fn footer(mut self, child: impl IntoElement) -> Self {
        self.footer = Some(child.into_any_element());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Sidebar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::for_inset(w, cx);
        let style = MenuStyle {
            selected: self.selected,
            change: self.change,
            palette: p,
            height: height(self.size) + design::space::COMPACT,
            collapsed: self.collapsed && self.collapsible == kit_sidebar::SidebarCollapsible::Icon,
            anchor: Rc::default(),
        };
        let collapsed_row = style
            .selected
            .as_ref()
            .and_then(|key| self.items.iter().position(|item| item.contains(key)));
        let inner = w.with_id(self.id.clone(), |w| {
            kit_sidebar::SidebarMenu::new()
                .gap(nav::GAP)
                .children(self.items.into_iter().map(|it| it.build(&style, w, cx)))
        });
        let menu = Menu {
            inner,
            anchor: style.anchor,
            collapsed_row,
            height: style.height,
            accent: p.accent,
        };
        kit_sidebar::Sidebar::new(self.id)
            .side(self.side)
            .collapsible(self.collapsible)
            .collapsed(self.collapsed)
            .w(self.width)
            .bg(p.layer)
            .text_color(p.ink)
            .border_color(p.stroke)
            .when_some(self.header, |d, header| d.header(header))
            .when_some(self.footer, |d, footer| d.footer(footer))
            .child(menu)
    }
}

/// The group fills its parent. Reuse a ResizableState across view changes to preserve sizes.
#[derive(IntoElement)]
pub struct Resizable {
    group: base::ResizablePanelGroup,
}
impl Resizable {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            group: base::h_resizable(id),
        }
    }
    pub fn vertical(mut self) -> Self {
        self.group = self.group.axis(Axis::Vertical);
        self
    }
    pub fn with_state(mut self, state: &Entity<ResizableState>) -> Self {
        self.group = self.group.with_state(state);
        self
    }
    pub fn child(mut self, panel: ResizablePanel) -> Self {
        self.group = self.group.child(panel);
        self
    }
    pub fn panel(self, content: impl IntoElement) -> Self {
        self.child(resizable_panel().child(content))
    }
    /// Compatibility spelling of [Self::on_change].
    pub fn on_resize(self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }
    /// Reports the panel sizes after resizing.
    pub fn on_change(mut self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static) -> Self {
        self.group = self.group.on_resize(move |state, w, cx| {
            let sizes = state.read(cx).sizes().clone();
            f(&sizes, w, cx);
        });
        self
    }
}
impl RenderOnce for Resizable {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.group.with_handle_appearance(Rc::new(|handle, w, cx| {
            use base::ResizeHandleState;
            let p = Palette::current(cx);
            let target = match handle.state() {
                ResizeHandleState::Idle => 0.,
                ResizeHandleState::Hovered => 0.55,
                ResizeHandleState::Pressed => 0.8,
                ResizeHandleState::Dragging => 1.,
            };
            let strength = crate::motion::transition(
                "divider-emphasis",
                target,
                crate::design::timing::CONTROL,
                w,
                cx,
            );
            let across = handle.axis() == Axis::Horizontal;
            let line = div()
                .flex_none()
                .flex()
                .bg(p.stroke_strong)
                .when_else(
                    across,
                    |d| d.w(px(1.)).h_full().items_center(),
                    |d| d.h(px(1.)).w_full().justify_center(),
                )
                .when(strength > 0., |d| {
                    d.child(
                        div()
                            .flex_none()
                            .rounded_full()
                            .bg(p.accent.opacity(strength))
                            .when_else(
                                across,
                                |d| d.w(px(3.)).h(px(36.) * strength).ml(px(-1.)),
                                |d| d.h(px(3.)).w(px(36.) * strength).mt(px(-1.)),
                            ),
                    )
                });
            Some(line.into_any_element())
        }))
    }
}
