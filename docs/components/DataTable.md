# DataTable · 通用数据表

`elegant_ui::component::DataTable`

## 使用与默认行为 · Usage and defaults

Implement the table delegate for column metadata, sorting and cell rendering. For a small, manually composed table, use Table. For controlled cell edits, use DataGrid.

点击列头排序，拖动列边缘调整宽度。选中单元格后用 Shift 和方向键扩选，再复制所选区域。

[Gallery · data_table](../../examples/gallery/integrations.rs#L521) · [API](../../API.md) · [Index](README.md)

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
