# MetricTable · 数据表格

`elegant_ui::component::MetricTable`

## 使用与默认行为 · Usage and defaults

Keep the scroll handle and rows outside render. Use height_for_rows to fit complete rows. The header reserves a summary line only if a column has a summary.

可滚动的虚拟行。点击表头切换排序，点击行切换选择。

[Gallery · table](../../examples/gallery/samples.rs#L2121) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn height_for_rows(&self, rows: usize) -> Pixels
pub fn new( id: impl Into<SharedString>, columns: Vec<Column>, rows: impl Into<Rc<[Row]>>, scroll: &UniformListScrollHandle, ) -> Self
pub fn selection( self, key: Option<SharedString>, select: impl Fn(SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn sorting( self, sort: Sort, change: impl Fn(usize, &mut Window, &mut App) + 'static, ) -> Self
```
