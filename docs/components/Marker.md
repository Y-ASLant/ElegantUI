# Marker · 内容标记

`elegant_ui::component::Marker`

## 使用与默认行为 · Usage and defaults

Choose a position, optional indicator and loading state.

在阅读位置和加载状态之间切换。

[Gallery · marker](../../examples/gallery/general.rs#L304) · [API](../../API.md) · [Index](README.md)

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
