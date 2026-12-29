# AccordionItem · 手风琴

`elegant_ui::component::AccordionItem`

## 使用与默认行为 · Usage and defaults

Set open for the initial row description, or supply expanded keys on the group. Use title, title_style and content_style to customize each row. Use accessibility_label for custom headers and accessibility_id for a stable automation identifier.

点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。

[Gallery · accordion](../../examples/gallery/controls.rs#L85) · [API](../../API.md) · [Index](README.md)

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn title(self, title: impl IntoElement) -> Self
pub fn open(self, value: bool) -> Self
pub fn title_style(self, style: StyleRefinement) -> Self
pub fn content_style(self, style: StyleRefinement) -> Self
pub fn hover(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self
pub fn new( key: impl Into<SharedString>, label: impl Into<SharedString>, body: impl IntoElement, ) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn disabled(self, value: bool) -> Self
```
