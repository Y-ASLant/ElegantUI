# Grid · 两万行表格

`elegant_ui::component::Grid`

## 使用与默认行为 · Usage and defaults

选择依赖稳定行键。筛选与折叠保留选择，删除记录清除对应选择。点击打开数据，拖动滚动条或点击表头排序。评分列使用自定义热力规则。

The first column stays pinned. Filtering preserves selected keys. Deleting rows clears their selection.

Scroll and sort a grid with twenty thousand records.

[Gallery · large_grid](../../gallery/src/api.rs#L288) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
pub fn set_selected_key( &mut self, key: Option<&str>, cx: &mut Context<'_, Self>, ) -> bool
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
