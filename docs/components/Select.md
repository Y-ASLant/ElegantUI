# Select · 下拉选择

`elegant_ui::component::Select`

## 使用与默认行为 · Usage and defaults

Use stable item keys. Empty lists are disabled. The host commits the selected key.

打开列表，用方向键移动、Enter 确认或 Esc 取消。

[Gallery · select](../../examples/gallery/samples.rs#L1865) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item( self, key: impl Into<SharedString>, label: impl Into<SharedString>, ) -> Self
pub fn items( self, items: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn placeholder(self, label: impl Into<SharedString>) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn compact(self, compact: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
