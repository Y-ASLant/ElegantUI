# PlotGrid · 多图网格

`elegant_ui::component::PlotGrid`

## 使用与默认行为 · Usage and defaults

按宿主提供的单元格进行排列。点击切换图表数量。布局根据可用空间选择行列数，改变布局时卡片会滑动到新位置。

Supply plot cells from the host. Keep sample buffers separate from the view layout.

Compare multiple time series in a responsive grid.

[Gallery · core_grid](../../examples/gallery/more.rs#L92) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let color = Palette::current(cx).accent;
    let cards = (0usize..4)
        .map(|i| {
            PlotCard::new(
                format!("plot-{i}"),
                format!("核心 {i}"),
                TimePlot::new(("trace", i), 0.0..2., 8.).line(Series::new(
                    color,
                    vec![(0., Some(3.)), (1., Some(5.)), (2., Some(1.))],
                )),
            )
        })
        .collect();
    div()
        .w_full()
        .h(px(168.))
        .child(PlotGrid::new("overview", cards))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let color = Palette::current(cx).accent;
    let cards = (0usize..4)
        .map(|i| {
            PlotCard::new(
                format!("plot-{i}"),
                format!("Core {i}"),
                TimePlot::new(("trace", i), 0.0..2., 8.).line(Series::new(
                    color,
                    vec![(0., Some(3.)), (1., Some(5.)), (2., Some(1.))],
                )),
            )
        })
        .collect();
    div()
        .w_full()
        .h(px(168.))
        .child(PlotGrid::new("overview", cards))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>, cards: Vec<PlotCard>) -> Self
pub fn captions(self, show: bool) -> Self
```
