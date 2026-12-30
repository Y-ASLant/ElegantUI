# Grid · 两万行表格

`elegant_ui::component::Grid`

## 使用与默认行为 · Usage and defaults

构造时传入行与列，选择依赖稳定行键。点击打开数据，拖动滚动条或点击表头排序。评分列使用自定义热力规则。

The first column remains pinned. Use background scheduling for large data and retain row keys.

Scroll and sort a grid with twenty thousand records.

[Gallery · large_grid](../../examples/gallery/api.rs#L288) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let grid = w.use_keyed_state("large", cx, |_, cx| {
        Grid::new(
            vec![Column::new("title", "文档", px(200.))],
            (0..20_000)
                .map(|i| Row::new(format!("file-{i}"), format!("文档 {i}")))
                .collect(),
            cx,
        )
    });
    div().w_full().h(px(170.)).child(grid)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let grid = w.use_keyed_state("large", cx, |_, cx| {
        Grid::new(
            vec![Column::new("title", "Documents", px(200.))],
            (0..20_000)
                .map(|i| Row::new(format!("file-{i}"), format!("Document {i}")))
                .collect(),
            cx,
        )
    });
    div().w_full().h(px(170.)).child(grid)
}
```

</details>

Traits · `Focusable`

## 构造与属性 · Construction and properties

```text
pub fn new( columns: Vec<Column>, roots: Vec<Row>, cx: &mut Context<'_, Self>, ) -> Self
pub fn multi_select(self, enabled: bool) -> Self
pub fn set_children( &mut self, key: impl Into<SharedString>, rows: Vec<Row>, cx: &mut Context<'_, Self>, )
pub fn replace_rows(&mut self, rows: Vec<Row>, cx: &mut Context<'_, Self>)
pub fn set_filter( &mut self, column: usize, query: &str, cx: &mut Context<'_, Self>, )
pub fn set_visible( &mut self, column: usize, visible: bool, cx: &mut Context<'_, Self>, )
pub fn move_column( &mut self, column: usize, by: isize, cx: &mut Context<'_, Self>, )
pub fn reset_columns(&mut self, cx: &mut Context<'_, Self>)
pub fn visible_columns(&self) -> impl Iterator<Item = usize> + '_
pub fn column_width(&self, i: usize) -> Option<Pixels>
pub fn selected(&self) -> Vec<String>
pub fn visible_rows(&self) -> impl Iterator<Item = &Row>
pub fn expand(&mut self, key: SharedString, cx: &mut Context<'_, Self>)
pub fn sort_by(&mut self, column: usize, cx: &mut Context<'_, Self>)
pub fn sort_by_background(&mut self, column: usize, cx: &mut Context<'_, Self>)
pub fn set_filter_background( &mut self, column: usize, query: &str, cx: &mut Context<'_, Self>, )
pub fn patch_rows( &mut self, updates: impl IntoIterator<Item = Row>, removed: &[SharedString], cx: &mut Context<'_, Self>, )
pub fn is_updating(&self) -> bool
pub fn is_sorting(&self) -> bool
pub fn export_tsv(&self, only_selection: bool) -> String
```
