# Plot · 绘图原语

`elegant_ui::component::Plot`

## 使用与默认行为 · Usage and defaults

由宿主定义数据及图形元素。切换数据序列，对比使用刻度和绘图原语绘制的结果。

Implement drawing through Kit plot primitives when a custom chart needs its own scales.

Draw a custom series and change its data.

[Gallery · plot_primitives](../../examples/gallery/integrations.rs#L132) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    struct Bars;
    impl IntoElement for Bars {
        type Element = PlotElement<Self>;
        fn into_element(self) -> Self::Element {
            PlotElement::new(self)
        }
    }
    impl Plot for Bars {
        fn paint(&mut self, bounds: kit::Bounds<kit::Pixels>, w: &mut Window, cx: &mut App) {
            let color = Palette::current(cx).accent;
            for (i, value) in [0.3, 0.5, 0.8].into_iter().enumerate() {
                let h = bounds.size.height * value;
                let p = kit::point(bounds.left() + px(36. * i as f32), bounds.bottom() - h);
                w.paint_quad(kit::fill(kit::Bounds::new(p, kit::size(px(24.), h)), color));
            }
        }
    }
    div().w(px(108.)).h(px(100.)).child(Bars)
}
```

## 构造与属性 · Construction and properties

```text
fn paint(&mut self, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App)
fn prepaint( &mut self, _bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App, ) -> Vec<AnyElement>
fn id(&self) -> Option<ElementId>
fn accessibility_label(&self) -> Option<SharedString>
fn interactive(&self) -> bool
fn appear(&mut self, _appear: PlotAppear, _window: &mut Window, _cx: &mut App)
fn appear_generation(&self) -> Option<u64>
fn tooltip_state( &self, _position: Point<Pixels>, _bounds: Bounds<Pixels>, _cx: &App, ) -> Option<TooltipState>
fn hover( &mut self, _hover: Option<&PlotHover>, _window: &mut Window, _cx: &mut App, )
fn tooltip( &self, _state: &TooltipState, _cursor: Point<Pixels>, _bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App, ) -> Option<AnyElement>
```
