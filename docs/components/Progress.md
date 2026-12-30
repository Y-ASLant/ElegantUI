# Progress · 进度条

`elegant_ui::component::Progress`

## 使用与默认行为 · Usage and defaults

初值零，限制在 0–100。逐步增加进度，或切换到不确定进度，观察扫动和减少动效时的表现。

Values are clamped to 0 through 100. Indeterminate movement follows the motion preference.

Change the progress value and preview an indeterminate state.

[Gallery · progress](../../examples/gallery/essentials.rs#L329) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "进度条";
    let child = Progress::new("progress")
        .label(text)
        .value(60.0)
        .indeterminate(false)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    let child = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().truncate().child(text))
        .child(child);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Progress bar";
    let child = Progress::new("progress")
        .label(text)
        .value(60.0)
        .indeterminate(false)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    let child = div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().truncate().child(text))
        .child(child);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn loading(self, value: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn value(self, value: f32) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn indeterminate(self, enabled: bool) -> Self
pub fn variant(self, status: Status) -> Self
```
