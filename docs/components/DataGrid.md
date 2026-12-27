# DataGrid · 可编辑表格

`elegant_ui::component::DataGrid`

## 使用与默认行为 · Usage and defaults

Use numeric_columns([1]) to align quantities. Enter or F2 starts editing. Tab commits and advances, Shift+Tab goes back. A failed paste leaves all original values in place.

选中单元格后按 Enter 编辑，Esc 取消。按住 Shift 选择区域，支持复制和粘贴。

[Gallery · data_grid](../../examples/gallery/suite.rs#L194) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<DataGridState>) -> Self
pub fn numeric_columns(self, columns: impl IntoIterator<Item = usize>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&[CellEdit], &mut Window, &mut App) + 'static, ) -> Self
```
