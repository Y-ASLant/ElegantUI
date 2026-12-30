# Switch · 开关

`elegant_ui::component::Switch`

## 使用与默认行为 · Usage and defaults

关闭，未提供说明时只显示开关。切换布尔状态。悬停时滑块会变大，最右侧展示禁用状态。

Initially unchecked. Write the next bool back to the model. The label names the control for assistive technology.

Toggle a setting and read the new value.

[Gallery · switch](../../examples/gallery/samples.rs#L1786) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    checked: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "接收通知";
    let child = Switch::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
    let child = div().flex().items_center().gap_2().child(text).child(child);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample(
    checked: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "Notifications";
    let child = Switch::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
    let child = div().flex().items_center().gap_2().child(text).child(child);
    child
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn track_focus(self, handle: &FocusHandle) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn tab_stop(self, enabled: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tooltip(self, tip: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn checked(self, checked: bool) -> Self
pub fn show_label(self, show: bool) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn label_side(self, side: Side) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
