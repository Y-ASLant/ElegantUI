# Skeleton · 骨架屏

`elegant_ui::component::Skeleton`

## 使用与默认行为 · Usage and defaults

Keep a loading placeholder mounted until the real content is ready.

切换加载和就绪状态。减少动效时占位图保持静止。

[Gallery · skeleton](../../examples/gallery/controls.rs#L255) · [API](../../API.md) · [Index](README.md)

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
