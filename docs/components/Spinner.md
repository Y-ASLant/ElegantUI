# Spinner · 加载指示器

`elegant_ui::component::Spinner`

## 使用与默认行为 · Usage and defaults

Use running to pause rotation. Reduced motion shows a static indicator.

点击预览三种尺寸的加载动画，3 秒后自动停止。减少动效时显示静态标签。

[Gallery · loading](../../examples/gallery/samples.rs#L2016) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn color(self, color: Hsla) -> Self
pub fn running(self, running: bool) -> Self
```
