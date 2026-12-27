# TimePlot · 折线图

`elegant_ui::component::TimePlot`

## 使用与默认行为 · Usage and defaults

The domain is a time range and ceiling. Missing samples split the line. Reuse Series handles between frames.

平滑曲线与虚线叠加。移动指针可对比两组数据的同一时刻。

[Gallery · plot](../../examples/gallery/samples.rs#L1771) · [API](../../API.md) · [Index](README.md)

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
