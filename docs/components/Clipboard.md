# Clipboard · 复制按钮

`elegant_ui::component::Clipboard`

## 使用与默认行为 · Usage and defaults

Set a fixed value or compute it on demand. Activation changes the system clipboard.

点击将 elegant-ui 写入剪贴板，复制成功后显示反馈。

[Gallery · clipboard](../../examples/gallery/general.rs#L188) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn value(self, value: impl Into<SharedString>) -> Self
pub fn value_fn( self, f: impl Fn(&mut Window, &mut App) -> SharedString + 'static, ) -> Self
pub fn tooltip(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_copied( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
