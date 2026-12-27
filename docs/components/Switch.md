# Switch · 开关

`elegant_ui::component::Switch`

## 使用与默认行为 · Usage and defaults

Initially unchecked. Write the next bool back to the model. The label names the control for assistive technology.

切换布尔状态。悬停时滑块会变大，最右侧展示禁用状态。

[Gallery · switch](../../examples/gallery/samples.rs#L1693) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn checked(self, checked: bool) -> Self
pub fn show_label(self, show: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
