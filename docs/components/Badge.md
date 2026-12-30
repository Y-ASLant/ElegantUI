# Badge · 徽标

`elegant_ui::component::Badge`

## 使用与默认行为 · Usage and defaults

默认显示圆点，指定零计数时隐藏，默认上限 99。点击铃铛清空未读数量，点击加号增加数量，超过 99 显示 99+。

Choose a numeric count or a dot. Configure the count cap and whether zero should appear. Use inline(true) next to text. The default overlays the trailing corner of an icon.

Inspect counts, overflow and notification indicators.

[Gallery · badge](../../examples/gallery/essentials.rs#L265) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "徽标";
    let child = Badge::new()
        .inline(true)
        .count(60)
        .child(text)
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
    let text = "Badge";
    let child = Badge::new()
        .inline(true)
        .count(60)
        .child(text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new() -> Self
pub fn inline(self, inline: bool) -> Self
pub fn count(self, value: usize) -> Self
pub fn dot(self) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn max(self, max: usize) -> Self
pub fn show_zero(self, visible: bool) -> Self
pub fn child(self, child: impl IntoElement) -> Self
pub fn variant(self, status: Status) -> Self
```
