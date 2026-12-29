# Toggle · 切换按钮

`elegant_ui::component::Toggle`

## 使用与默认行为 · Usage and defaults

A controlled pressed button. Pass checked and store the next bool from OnChange. Keep the label stable as the state changes.

点击置顶，再次点击取消。也可用空格键切换。

[Gallery · toggle_button](../../examples/gallery/families.rs#L144) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, name: &str) -> Self
pub fn tooltip(self, text: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn checked(self, checked: bool) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
