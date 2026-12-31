//! Standalone navigation and feedback controls for ordinary GPUI views.

use super::*;
use crate::design;
use crate::theme;
use std::{panic::AssertUnwindSafe, sync::Arc};

// Only store an immutable callback handle on the data model. GPUI listeners
// may hold a WeakEntity. Invoking one still requires a live Window and App.
type CrumbClick = AssertUnwindSafe<Arc<dyn Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync>>;

/// A segment of a breadcrumb path. Keys are independent of translated labels.
pub struct BreadcrumbItem {
    click: Option<CrumbClick>,
    key: SharedString,
    label: SharedString,
    disabled: bool,
}
impl BreadcrumbItem {
    pub fn on_click(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        self.click = Some(AssertUnwindSafe(Arc::new(f)));
        self
    }
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            click: None,
            label: label.into(),
            disabled: false,
        }
    }
}
impl Disableable for BreadcrumbItem {
    fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A controlled path. The last segment is the current location. Only enabled
/// ancestors are actionable, including via keyboard activation.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    change: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Breadcrumb {
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
    pub fn child(self, item: impl Into<BreadcrumbItem>) -> Self {
        self.item(item.into())
    }
    pub fn children(self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>) -> Self {
        self.items(items.into_iter().map(Into::into))
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }
    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let n = self.items.len();
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        div()
            .id(self.id)
            .role(Role::Navigation)
            .flex()
            .items_center()
            .min_w_0()
            .flex_wrap()
            .when(rtl, |d| d.flex_row_reverse())
            .children(self.items.into_iter().enumerate().map(|(i, item)| {
                let current = i + 1 == n;
                let change = self.change.clone();
                let disabled = self.disabled || item.disabled;
                let key = item.key;
                let text = div()
                    .debug_selector(|| format!("crumb-label-{key}"))
                    .min_w_0()
                    .truncate()
                    .line_height(theme::line_height())
                    .child(item.label.clone());
                let face = if current || (change.is_none() && item.click.is_none()) {
                    div()
                        .h(height(self.size))
                        .flex()
                        .items_center()
                        .min_w_0()
                        .px(design::space::scaled(design::space::ICON_TEXT))
                        .text_color(if current { p.ink } else { p.muted })
                        .when(current, |d| d.font_weight(theme::LABEL_WEIGHT))
                        .when(disabled, |d| d.opacity(design::opacity::DISABLED))
                        .child(text)
                        .into_any_element()
                } else {
                    base::Button::new(key.clone())
                        .debug_selector(|| format!("crumb-{key}"))
                        .accessibility_label(item.label)
                        .h(height(self.size))
                        .px(design::space::scaled(design::space::ICON_TEXT))
                        .min_w_0()
                        .rounded(design::radius::control())
                        .text_color(p.muted)
                        .when(!disabled, |b| b.hover(move |s| s.text_color(p.ink)))
                        .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                        .disabled(disabled)
                        .when(disabled, |b| b.opacity(design::opacity::DISABLED))
                        .child(text)
                        .map(crate::ButtonExt::with_feedback)
                        .on_click(move |ev, w, cx| {
                            if let Some(f) = &item.click {
                                f(ev, w, cx);
                            } else if let Some(f) = &change {
                                f(&key, w, cx)
                            }
                        })
                        .into_any_element()
                };
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .text_size(design::typography::body())
                    .when(rtl, |d| d.flex_row_reverse())
                    .when(i > 0, |d| {
                        d.child(
                            crate::icon(if rtl { "ChevronLeft" } else { "ChevronRight" }, p.faint)
                                .size(design::typography::detail()),
                        )
                    })
                    .child(face)
            }))
    }
}

/// A keyboard-accessible inline action. Supply an explicit, trusted URL with
/// `href`, or use `on_click` alone for navigation inside your application.
#[derive(IntoElement)]
pub struct Link {
    pub(super) size: ControlSize,
    id: ElementId,
    label: SharedString,
    href: Option<SharedString>,
    click: Option<Callback<ClickEvent>>,
    pub(super) disabled: bool,
}
impl Link {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "".into(),
            href: None,
            size: ControlSize::Medium,
            click: None,
            disabled: false,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = text.into();
        self
    }
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.click = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Link {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        let label = if self.label.is_empty() {
            self.href.clone().unwrap_or_default()
        } else {
            self.label
        };
        let disabled = self.disabled || self.href.is_none() && self.click.is_none();
        let response = action::Response::sample(&self.id, disabled, w, cx);
        let underline = design::opacity::LINK_UNDERLINE;
        let opacity = underline + (1. - underline) * response.hover;
        let press = response.press;
        response
            .bind(base::Button::new(self.id))
            .debug_selector(|| "inline-link".into())
            .role(Role::Link)
            .text_size(design::typography::control_label(self.size))
            .line_height(theme::line_height())
            .accessibility_label(label.clone())
            .disabled(disabled)
            .text_color(p.accent)
            .text_decoration_1()
            .text_decoration_color(p.accent.opacity(opacity))
            .when_else(
                disabled,
                |b| b.opacity(design::opacity::DISABLED),
                |b| b.cursor_pointer().opacity(1. - 0.35 * press),
            )
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .child(label)
            .on_click(move |event, w, cx| {
                if let Some(href) = &self.href {
                    cx.open_url(href);
                }
                if let Some(f) = &self.click {
                    f(event, w, cx);
                }
            })
    }
}

/// A single disclosure with the same measured-height animation as Accordion.
#[derive(IntoElement)]
pub struct Collapsible {
    motion_id: Option<ElementId>,
    id: ElementId,
    label: SharedString,
    open: bool,
    body: Option<AnyElement>,
    change: Option<Callback<bool>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl Collapsible {
    pub fn motion_id(mut self, id: impl Into<ElementId>) -> Self {
        self.motion_id = Some(id.into());
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: "".into(),
            open: false,
            motion_id: None,
            body: None,
            change: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.label = text.into();
        self
    }
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
    pub fn content(mut self, body: impl IntoElement) -> Self {
        self.body = Some(body.into_any_element());
        self
    }
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Collapsible {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut section = Accordion::new(self.id)
            .when_some(self.motion_id, |a, id| a.motion_id(id))
            .with_size(self.size)
            .disabled(self.disabled)
            .item(AccordionItem::new(
                "body",
                self.label,
                self.body.unwrap_or_else(|| div().into_any_element()),
            ));
        if self.open {
            section = section.expanded(["body"]);
        }
        section.when_some(self.change, |d, f| {
            d.on_change(move |items, w, cx| f(&!items.is_empty(), w, cx))
        })
    }
}

/// A star rating using Kit's selection, focus and keyboard behavior.
#[derive(IntoElement)]
pub struct Rating {
    id: ElementId,
    value: usize,
    max: usize,
    color: Option<Hsla>,
    change: Option<Callback<usize>>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}
impl Rating {
    pub fn on_click(self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0,
            max: 5,
            color: None,
            change: None,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn value(mut self, value: usize) -> Self {
        self.value = value;
        self
    }
    pub fn max(mut self, max: usize) -> Self {
        self.max = max.max(1);
        self
    }
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Rating {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        gpui_kit::component::rating::Rating::new(self.id)
            .max(self.max)
            .value(self.value.min(self.max))
            .when(self.disabled, |rating| {
                rating.opacity(design::opacity::DISABLED)
            })
            .color(control_color(self.color).unwrap_or_else(|| Palette::current(cx).accent))
            .with_size(self.size)
            .disabled(self.disabled)
            .when_some(self.change, |d, f| d.on_click(move |n, w, cx| f(n, w, cx)))
    }
}

/// Copy plain text on activation. Kit handles clipboard access, the success
/// glyph, and its reset timer. The callback receives the value actually copied.
#[derive(IntoElement)]
pub struct Clipboard {
    inner: clipboard::Clipboard,
}
impl Clipboard {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: clipboard::Clipboard::new(id).with_size(ControlSize::Medium),
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(label);
        self
    }
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.inner = self.inner.value(value);
        self
    }
    pub fn value_fn(mut self, f: impl Fn(&mut Window, &mut App) -> SharedString + 'static) -> Self {
        self.inner = self.inner.value_fn(f);
        self
    }
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.tooltip(text);
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_id(id);
        self
    }
    pub fn tooltip_show_delay(mut self, delay: std::time::Duration) -> Self {
        self.inner = self.inner.tooltip_show_delay(delay);
        self
    }
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(label);
        self
    }
    pub fn on_copied(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_copied(move |value, w, cx| f(&value, w, cx));
        self
    }
}
impl Sizable for Clipboard {
    fn with_size(mut self, size: impl Into<ControlSize>) -> Self {
        self.inner = self.inner.with_size(size);
        self
    }
}
impl RenderOnce for Clipboard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.inner
    }
}
