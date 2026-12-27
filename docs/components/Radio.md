# Radio · 单选框

`elegant_ui::component::Radio`

## 使用与默认行为 · Usage and defaults

Unchecked by default. Keep the selected key in the parent and group related choices.

选择显示密度，使用方向键切换选项。禁用项会被跳过。

[Gallery · radio](../../examples/gallery/essentials.rs#L99) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn checked(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
