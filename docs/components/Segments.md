# Segments · 分段控件

`elegant_ui::component::Segments`

## 使用与默认行为 · Usage and defaults

Use stable keys. Give every icon-only Segment a localized accessibility_label. Arrow keys follow the layout direction.

在互斥选项之间切换，选中标记会跟随目标位置和宽度移动。

[Gallery · segments](../../examples/gallery/samples.rs#L1775) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn items(self, items: impl IntoIterator<Item = Segment>) -> Self
pub fn item(self, item: Segment) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn full_width(self, full_width: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
