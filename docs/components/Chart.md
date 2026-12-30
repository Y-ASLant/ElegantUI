# Chart · 通用图表

`elegant_ui::component::Chart`

## 使用与默认行为 · Usage and defaults

默认柱状图，空数据展示无数据提示。点击箭头切换图表，悬停查看数据。支持柱状、折线、面积、环形、雷达、蜡烛、桑基、散点和径向条形图。

Set a label and unit, then use legend(true) to show category values. Use TimePlot for continuous time data. Use scatter for numeric pairs and radial_bars with a positive maximum for concentric rings. Empty data displays a placeholder.

Switch chart types and inspect the values.

[Gallery · chart](../../examples/gallery/advanced.rs#L499) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    div()
        .w_full()
        .h(px(144.))
        .child(Chart::new("week").label("导出数量").data([
            ("周一", 18.),
            ("周二", 29.),
            ("周三", 21.),
        ]))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    div()
        .w_full()
        .h(px(144.))
        .child(Chart::new("week").label("Export count").data([
            ("Mon", 18.),
            ("Tue", 29.),
            ("Wed", 21.),
        ]))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn data<K: Into<SharedString>>( self, values: impl IntoIterator<Item = (K, f64)>, ) -> Self
pub fn variant(self, kind: ChartKind) -> Self
pub fn scatter( id: impl Into<ElementId>, points: impl IntoIterator<Item = (f64, f64)>, ) -> Self
pub fn radial_bars<K: Into<SharedString>>( id: impl Into<ElementId>, values: impl IntoIterator<Item = (K, f64)>, maximum: f64, ) -> Self
pub fn candlesticks( id: impl Into<ElementId>, values: impl IntoIterator<Item = Candle>, ) -> Self
pub fn sankey( id: impl Into<ElementId>, nodes: impl IntoIterator<Item = impl Into<SharedString>>, links: impl IntoIterator<Item = SankeyLink>, ) -> Self
pub fn label(self, name: impl Into<SharedString>) -> Self
pub fn color(self, color: Hsla) -> Self
pub fn unit(self, unit: impl Into<SharedString>) -> Self
pub fn legend(self, visible: bool) -> Self
pub fn interactive(self, value: bool) -> Self
pub fn animate(self, value: bool) -> Self
```
