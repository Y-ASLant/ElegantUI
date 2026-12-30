# ProgressCircle · 环形进度

`elegant_ui::component::ProgressCircle`

## 使用与默认行为 · Usage and defaults

初值零，默认确定进度。每次推进 20%，到达 100% 后可重置。

Set a percentage from zero to 100 or use loading(true) for indeterminate work. Provide an accessibility label. Set a larger size when displaying text inside the ring.

Switch between progress and loading indicators.

[Gallery · progress_circle](../../examples/gallery/families.rs#L294) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let child = ProgressCircle::new("export")
        .accessibility_label("导出进度")
        .value(60.0)
        .loading(false)
        .with_size(ControlSize::Medium);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let child = ProgressCircle::new("export")
        .accessibility_label("Export progress")
        .value(60.0)
        .loading(false)
        .with_size(ControlSize::Medium);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> ProgressCircle
pub fn loading(self, loading: bool) -> ProgressCircle
pub fn color(self, color: impl Into<Hsla>) -> ProgressCircle
pub fn value(self, value: f32) -> ProgressCircle
pub fn accessibility_label( self, label: impl Into<SharedString>, ) -> ProgressCircle
pub fn accessibility_id(self, id: impl Into<SharedString>) -> ProgressCircle
```
