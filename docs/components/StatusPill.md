# StatusPill · 状态标签

`elegant_ui::component::StatusPill`

## 使用与默认行为 · Usage and defaults

中性，默认仅展示状态。用文字和不同颜色的指示点区分状态。

Neutral by default. Use button to make the entire rounded face interactive.

Compare normal, warning and pending indicators.

[Gallery · pill](../../examples/gallery/samples.rs#L1839) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "正常";
    let child = StatusPill::new(text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Normal";
    let child = StatusPill::new(text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(label: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn button(self, id: impl Into<ElementId>) -> Button
```
