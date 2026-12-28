# Keycaps · 快捷键

`elegant_ui::component::Keycaps`

## 使用与默认行为 · Usage and defaults

Supply key labels or resolve a binding for an action in the current focus context. A missing shortcut returns None.

用独立键帽展示组合键。按下这组快捷键可以聚焦画廊搜索。

[Gallery · keycaps](../../examples/gallery/samples.rs#L1945) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn label(text: impl Into<SharedString>) -> Self
pub fn appearance(self, enabled: bool) -> Self
pub fn outline(self) -> Self
pub fn format(stroke: &Keystroke) -> String
pub fn binding_for_action( action: &dyn Action, context: Option<&str>, w: &Window, ) -> Option<Self>
pub fn binding_for_action_in( action: &dyn Action, focus: &FocusHandle, w: &Window, ) -> Option<Self>
pub fn global_binding_for_action( action: &dyn Action, w: &Window, ) -> Option<Self>
pub fn new(keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self
pub fn inactive(self, off: bool) -> Self
pub fn flash(self, value: f32) -> Self
```
