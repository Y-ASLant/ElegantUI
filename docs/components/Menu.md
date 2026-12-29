# Menu · 窗口菜单

`elegant_ui::component::Menu`

## 使用与默认行为 · Usage and defaults

Use stable command keys. Disabled rows cannot commit a selection. on_change reports activation of a leaf. Use Command when highlighting and confirming must be handled separately.

打开菜单并选择视图。回调使用选项键显示通知。

[Gallery · menu](../../examples/gallery/api.rs#L168) · [API](../../API.md) · [Index](README.md)

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(items: Vec<MenuItem>) -> Self
pub fn show_at(self, at: Point<Pixels>, w: &mut Window, cx: &mut App) -> bool
```

## 事件 · Events

```text
pub fn on_change( self, callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
