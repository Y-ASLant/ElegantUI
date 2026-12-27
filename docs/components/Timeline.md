# Timeline · 事件时间线

`elegant_ui::component::Timeline`

## 使用与默认行为 · Usage and defaults

Items start collapsed unless expanded keys are supplied. Use timestamps and semantic status variants.

点击事件标题展开状态说明，可同时查看多个阶段。

[Gallery · event_timeline](../../examples/gallery/suite.rs#L357) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, item: TimelineItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = TimelineItem>) -> Self
pub fn expanded( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
