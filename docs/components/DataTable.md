# DataTable · 通用数据表

`elegant_ui::component::DataTable`

## 使用与默认行为 · Usage and defaults

委托提供行列，范围选择需显式启用。点击列头排序，拖动列边缘调整宽度。选中单元格后用 Shift 和方向键扩选，再复制所选区域。

Implement the table delegate for column metadata, sorting and cell rendering. For a small, manually composed table, use Table. For controlled cell edits, use DataGrid.

Inspect sortable columns and row selection.

[Gallery · data_table](../../examples/gallery/integrations.rs#L528) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    struct Rows;
    impl TableDelegate for Rows {
        fn columns_count(&self, _: &App) -> usize {
            2
        }
        fn rows_count(&self, _: &App) -> usize {
            100
        }
        fn column(&self, i: usize, _: &App) -> TableColumn {
            TableColumn::new(format!("col-{i}"), ["编号", "文件名"][i]).width(px(140.))
        }
        fn render_td(
            &mut self,
            row: usize,
            col: usize,
            _: &mut Window,
            _: &mut Context<TableState<Self>>,
        ) -> impl IntoElement {
            div().child(if col == 0 {
                row.to_string()
            } else {
                format!("文档 {row}")
            })
        }
    }
    let state = w.use_keyed_state("table", cx, |w, cx| TableState::new(Rows, w, cx));
    div().w_full().h(px(200.)).child(
        DataTable::new(&state)
            .accessibility_label("全部文档")
            .with_size(ControlSize::Medium),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    struct Rows;
    impl TableDelegate for Rows {
        fn columns_count(&self, _: &App) -> usize {
            2
        }
        fn rows_count(&self, _: &App) -> usize {
            100
        }
        fn column(&self, i: usize, _: &App) -> TableColumn {
            TableColumn::new(format!("col-{i}"), ["ID", "File name"][i]).width(px(140.))
        }
        fn render_td(
            &mut self,
            row: usize,
            col: usize,
            _: &mut Window,
            _: &mut Context<TableState<Self>>,
        ) -> impl IntoElement {
            div().child(if col == 0 {
                row.to_string()
            } else {
                format!("Document {row}")
            })
        }
    }
    let state = w.use_keyed_state("table", cx, |w, cx| TableState::new(Rows, w, cx));
    div().w_full().h(px(200.)).child(
        DataTable::new(&state)
            .accessibility_label("All documents")
            .with_size(ControlSize::Medium),
    )
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<TableState<D>>) -> DataTable<D>
pub fn accessibility_label(self, label: impl Into<SharedString>) -> DataTable<D>
pub fn accessibility_id(self, id: impl Into<SharedString>) -> DataTable<D>
pub fn stripe(self, stripe: bool) -> DataTable<D>
pub fn scroll_bounce(self, enabled: bool) -> DataTable<D>
pub fn bordered(self, bordered: bool) -> DataTable<D>
pub fn header_row_height(self, height: impl Into<Pixels>) -> DataTable<D>
pub fn fixed_cols_border(self, fixed_cols_border: bool) -> DataTable<D>
pub fn scrollbar_visible(self, vertical: bool, horizontal: bool) -> DataTable<D>
pub fn scrollbar_mode(self, mode: ScrollbarMode) -> DataTable<D>
```
