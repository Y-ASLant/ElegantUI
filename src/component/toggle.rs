//! Kit owns activation and group navigation. Apply Fluent selection and
//! disabled colors to each item, including individually disabled children.
use super::*;
use crate::design;
use crate::theme;
use gpui_kit::component::button as kit_button;

/// A controlled button that keeps its pressed state until the next activation.
#[derive(IntoElement)]
pub struct Toggle {
    inner: kit_button::Toggle,
    checked: bool,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}

impl Toggle {
    pub fn on_click(self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: kit_button::Toggle::new(id),
            checked: false,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn label(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.label(text);
        self
    }
    /// Give icon-only toggles a tooltip to provide an accessible name.
    pub fn icon(mut self, name: &str) -> Self {
        self.inner = self.inner.icon(theme::glyph(name));
        self
    }
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.tooltip(text);
        self
    }
    pub fn tooltip_show_delay(mut self, delay: std::time::Duration) -> Self {
        self.inner = self.inner.tooltip_show_delay(delay);
        self
    }
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    pub fn on_change(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_click(f);
        self
    }
    fn build(self, group_disabled: bool, p: Palette) -> kit_button::Toggle {
        let disabled = self.disabled || group_disabled;
        self.inner
            .checked(self.checked)
            .disabled(disabled)
            .with_size(self.size)
            .line_height(theme::line_height())
            .when(self.checked, |item| {
                item.bg(p.accent.opacity(design::opacity::SELECTED))
                    .text_color(p.ink)
            })
            .when(disabled, |item| item.opacity(design::opacity::DISABLED))
    }
}

impl ToggleVariants for Toggle {
    fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.inner = self.inner.with_variant(variant);
        self
    }
}
impl ParentElement for Toggle {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.inner.extend(elements);
    }
}
impl Styled for Toggle {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}
impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.build(false, Palette::current(cx))
    }
}

/// A toolbar of pressed buttons. The group owns activation and reports the
/// requested state of every item in declaration order.
#[derive(IntoElement)]
pub struct ToggleGroup {
    inner: kit_button::ToggleGroup,
    items: Vec<Toggle>,
    pub(super) disabled: bool,
    pub(super) size: ControlSize,
}

impl ToggleGroup {
    pub fn on_click(self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static) -> Self {
        self.on_change(f)
    }

    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            inner: kit_button::ToggleGroup::new(id),
            items: Vec::new(),
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn child(mut self, item: Toggle) -> Self {
        self.items.push(item);
        self
    }
    pub fn children(mut self, items: impl IntoIterator<Item = Toggle>) -> Self {
        self.items.extend(items);
        self
    }
    /// Join the borders without changing the selection model.
    pub fn segmented(mut self) -> Self {
        self.inner = self.inner.segmented();
        self
    }
    /// Allow at most one checked item. Activating it again clears the group.
    pub fn single(mut self) -> Self {
        self.inner = self.inner.single();
        self
    }
    pub fn accessibility_label(mut self, text: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_label(text);
        self
    }
    pub fn accessibility_id(mut self, id: impl Into<SharedString>) -> Self {
        self.inner = self.inner.accessibility_id(id);
        self
    }
    pub fn on_change(mut self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static) -> Self {
        self.inner = self.inner.on_click(move |values, w, cx| f(values, w, cx));
        self
    }
}
impl ToggleVariants for ToggleGroup {
    fn with_variant(mut self, variant: ToggleVariant) -> Self {
        self.inner = self.inner.with_variant(variant);
        self
    }
}
impl Styled for ToggleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}
impl RenderOnce for ToggleGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = Palette::current(cx);
        self.inner
            .with_size(self.size)
            .disabled(self.disabled)
            .children(
                self.items
                    .into_iter()
                    .map(|item| item.build(self.disabled, p)),
            )
    }
}
