# Separator · 分隔线

`elegant_ui::component::Separator`

## 使用与默认行为 · Usage and defaults

默认用于视觉分隔，文字按需提供。切换带文字的实线与虚线。也支持垂直分隔线。

Choose orientation and optional caption. Treat it as decorative unless it carries information.

Compare horizontal and vertical dividers.

[Gallery · separator](../../examples/gallery/general.rs#L77) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Separator::horizontal().label("更多选项")
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Separator::horizontal().label("More options")
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn vertical() -> Separator
pub fn horizontal() -> Separator
pub fn vertical_dashed() -> Separator
pub fn horizontal_dashed() -> Separator
pub fn label(self, label: impl Into<SharedString>) -> Separator
pub fn color(self, color: impl Into<Hsla>) -> Separator
pub fn dashed(self) -> Separator
```
