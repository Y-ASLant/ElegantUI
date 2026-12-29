# ShimmerText · 文字流光

`elegant_ui::component::ShimmerText`

## 使用与默认行为 · Usage and defaults

Use for transient loading or emphasis. Avoid continuously animating offscreen content.

点击开始播放文字流光，完成后停止。开启减少动效可查看静态显示。

[Gallery · shimmer_text](../../examples/gallery/general.rs#L336) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    ShimmerText::new("正在载入工作区")
}
```

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<SharedString>) -> ShimmerText
pub fn id(self, id: impl Into<ElementId>) -> ShimmerText
pub fn with_shimmer_style(self, style: ShimmerStyle) -> ShimmerText
pub fn duration(self, duration: Duration) -> ShimmerText
pub fn highlight_color(self, color: impl Into<Hsla>) -> ShimmerText
pub fn spread(self, spread: impl Into<ShimmerSpread>) -> ShimmerText
pub fn reverse(self, reverse: bool) -> ShimmerText
pub fn once(self, once: bool) -> ShimmerText
```
