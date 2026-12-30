# Skeleton · 骨架屏

`elegant_ui::component::Skeleton`

## 使用与默认行为 · Usage and defaults

默认显示占位，加载完毕后显示子内容。切换加载和就绪状态。减少动效时占位图保持静止。

Keep a loading placeholder mounted until the real content is ready.

Switch from loading placeholders to content.

[Gallery · skeleton](../../examples/gallery/controls.rs#L279) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let child = Skeleton::new("lines")
        .lines(3)
        .loading(true)
        .child("Ready")
        .with_size(ControlSize::Medium);
    child
}
```

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn secondary(self) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn lines(self, count: usize) -> Self
pub fn avatar(self, visible: bool) -> Self
pub fn loading(self, value: bool) -> Self
pub fn child(self, content: impl IntoElement) -> Self
```
