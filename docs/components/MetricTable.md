# MetricTable · 数据表格

`elegant_ui::component::MetricTable`

## 使用与默认行为 · Usage and defaults

默认未选中行，列摘要存在时共享摘要行。可滚动的虚拟行。点击表头切换排序，点击行切换选择。

Keep the scroll handle and rows outside render. Use height_for_rows to fit complete rows. The header reserves a summary line only if a column has a summary.

Select a folder and change the sort order.

[Gallery · table](../../gallery/src/samples.rs#L2224) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
