# PlotGrid · 多图网格

`elegant_ui::component::PlotGrid`

## 使用与默认行为 · Usage and defaults

Supply plot cells from the host. Keep sample buffers separate from the view layout.

点击切换图表数量。布局根据可用空间选择行列数，改变布局时卡片会滑动到新位置。

[Gallery · core_grid](../../examples/gallery/more.rs#L90) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>, cards: Vec<PlotCard>) -> Self
pub fn captions(self, show: bool) -> Self
```
