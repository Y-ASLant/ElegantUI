# Accordion · 手风琴

`elegant_ui::component::Accordion`

## 使用与默认行为 · Usage and defaults

Store expanded keys in the host. Explicit group keys override individual open flags. on_toggle_click receives indices in display order.

点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。

[Gallery · accordion](../../examples/gallery/controls.rs#L85) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn items(self, items: impl IntoIterator<Item = AccordionItem>) -> Self
pub fn item(self, item: AccordionItem) -> Self
pub fn bordered(self, bordered: bool) -> Self
pub fn multiple(self, multiple: bool) -> Self
pub fn expanded( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_toggle_click( self, callback: impl Fn(&[usize], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
