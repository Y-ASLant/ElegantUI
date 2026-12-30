# Marker · 内容标记

`elegant_ui::component::Marker`

## 使用与默认行为 · Usage and defaults

由宿主指定位置，指示器和加载状态可选。在阅读位置和加载状态之间切换。

Choose a position, optional indicator and loading state.

Mark the boundary between old and new content.

[Gallery · marker](../../examples/gallery/general.rs#L317) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Marker::new()
        .id("read")
        .with_variant(MarkerVariant::Separator)
        .content(MarkerContent::new().text("以下为新消息"))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Marker::new()
        .id("read")
        .with_variant(MarkerVariant::Separator)
        .content(MarkerContent::new().text("New messages below"))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new() -> Marker
pub fn id(self, id: impl Into<ElementId>) -> Marker
pub fn role(self, role: impl Into<RoleOverride>) -> Marker
pub fn with_variant(self, variant: MarkerVariant) -> Marker
pub fn alignment(self, alignment: MarkerAlignment) -> Marker
pub fn loading(self, loading: bool) -> Marker
pub fn with_loading_style(self, loading_style: MarkerLoadingStyle) -> Marker
pub fn with_shimmer_style(self, shimmer_style: ShimmerStyle) -> Marker
pub fn separator_style(self, style: StyleRefinement) -> Marker
pub fn icon(self, icon: MarkerIcon) -> Marker
pub fn content(self, content: MarkerContent) -> Marker
```
