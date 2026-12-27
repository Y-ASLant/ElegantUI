# Plot · 绘图原语

`elegant_ui::component::Plot`

## 使用与默认行为 · Usage and defaults

Implement drawing through Kit plot primitives when a custom chart needs its own scales.

切换数据序列，对比使用刻度和绘图原语绘制的结果。

[Gallery · plot_primitives](../../examples/gallery/integrations.rs#L129) · [API](../../API.md) · [Index](README.md)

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
