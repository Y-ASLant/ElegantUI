# Grid · 两万行表格

`elegant_ui::component::Grid`

## 使用与默认行为 · Usage and defaults

The first column remains pinned. Use background scheduling for large data and retain row keys.

点击打开数据，拖动滚动条或点击表头排序。评分列使用自定义热力规则。

[Gallery · large_grid](../../examples/gallery/api.rs#L286) · [API](../../API.md) · [Index](README.md)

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
