# TimePlot · 折线图

`elegant_ui::component::TimePlot`

## 使用与默认行为 · Usage and defaults

宿主给定时间范围和上限，缺失值断开曲线。平滑曲线与虚线叠加。移动指针可对比两组数据的同一时刻。

The domain is a time range and ceiling. Missing samples split the line. Reuse Series handles between frames.

Inspect a time series and compare values under the pointer.

[Gallery · plot](../../examples/gallery/samples.rs#L1865) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let color = Palette::current(cx).accent;
    let series = Series::new(color, vec![(0., Some(8.)), (1., Some(12.)), (2., Some(5.))]);
    div()
        .w_full()
        .h(px(104.))
        .child(TimePlot::new("load", 0.0..2., 16.).line(series))
}
```

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>, time: Range<f64>, ceiling: f64) -> Self
pub fn line(self, line: Series) -> Self
pub fn gap(self, range: Range<f64>, label: impl Into<SharedString>) -> Self
pub fn animate_scale(self, enabled: bool) -> Self
pub fn readout(self, show: bool) -> Self
pub fn grid(self, show: bool) -> Self
pub fn cursor(self, show: bool) -> Self
```
