# MetricTable · 数据表格

`elegant_ui::component::MetricTable`

## 使用与默认行为 · Usage and defaults

默认未选中行，列摘要存在时共享摘要行。可滚动的虚拟行。点击表头切换排序，点击行切换选择。

Keep the scroll handle and rows outside render. Use height_for_rows to fit complete rows. The header reserves a summary line only if a column has a summary.

Select a folder and change the sort order.

[Gallery · table](../../examples/gallery/samples.rs#L2224) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let scroll = w.use_keyed_state("rows", cx, |_, _| kit::UniformListScrollHandle::new());
    let rows = vec![
        Row::new("a", "文档").cell(CellValue::new("24", 24.)),
        Row::new("b", "图片").cell(CellValue::new("12", 12.)),
    ];
    let table = MetricTable::new(
        "summary",
        vec![
            Column::new("name", "项目", px(0.)),
            Column::new("count", "数量", px(80.)),
        ],
        rows,
        scroll.read(cx),
    );
    div().w_full().h(px(124.)).child(table)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let scroll = w.use_keyed_state("rows", cx, |_, _| kit::UniformListScrollHandle::new());
    let rows = vec![
        Row::new("a", "Documents").cell(CellValue::new("24", 24.)),
        Row::new("b", "Pictures").cell(CellValue::new("12", 12.)),
    ];
    let table = MetricTable::new(
        "summary",
        vec![
            Column::new("name", "Project", px(0.)),
            Column::new("count", "Quantity", px(80.)),
        ],
        rows,
        scroll.read(cx),
    );
    div().w_full().h(px(124.)).child(table)
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn height_for_rows(&self, rows: usize) -> Pixels
pub fn new( id: impl Into<SharedString>, columns: Vec<Column>, rows: impl Into<Rc<[Row]>>, scroll: &UniformListScrollHandle, ) -> Self
pub fn selection( self, key: Option<SharedString>, select: impl Fn(SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn sorting( self, sort: Sort, change: impl Fn(usize, &mut Window, &mut App) + 'static, ) -> Self
```
