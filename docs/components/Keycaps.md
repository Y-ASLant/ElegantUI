# Keycaps · 快捷键

`elegant_ui::component::Keycaps`

## 使用与默认行为 · Usage and defaults

按输入的按键序列显示，空序列无键帽。用独立键帽展示组合键。按下这组快捷键可以聚焦画廊搜索。

Supply key labels or resolve a binding for an action in the current focus context. A missing shortcut returns None.

Display shortcuts using platform-specific key names.

[Gallery · keycaps](../../examples/gallery/samples.rs#L1951) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Ctrl+Shift+P";
    let child = Keycaps::new(text.split('+')).with_size(ControlSize::Medium);
    child
}
```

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
