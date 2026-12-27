# ShimmerText · 文字流光

`elegant_ui::component::ShimmerText`

## 使用与默认行为 · Usage and defaults

Use for transient loading or emphasis. Avoid continuously animating offscreen content.

点击开始播放文字流光，完成后停止。开启减少动效可查看静态显示。

[Gallery · shimmer_text](../../examples/gallery/general.rs#L333) · [API](../../API.md) · [Index](README.md)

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
