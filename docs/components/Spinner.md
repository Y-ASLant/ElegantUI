# Spinner · 加载指示器

`elegant_ui::component::Spinner`

## 使用与默认行为 · Usage and defaults

默认运行，减少动效时保留静态提示。点击预览三种尺寸的加载动画，3 秒后自动停止。减少动效时显示静态标签。

Use running to pause rotation. Customize the icon or easing curve. Reduced motion shows a static indicator.

Compare running and paused activity indicators.

[Gallery · loading](../../examples/gallery/samples.rs#L2059) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let child = Spinner::new("busy")
        .running(true)
        .with_size(ControlSize::Medium);
    child
}
```

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn icon(self, icon: impl Into<Icon>) -> Self
pub fn ease( self, f: impl Fn(f32) -> f32 + Send + Sync + UnwindSafe + RefUnwindSafe + 'static, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn color(self, color: Hsla) -> Self
pub fn running(self, running: bool) -> Self
```
