# DataGrid · 可编辑表格

`elegant_ui::component::DataGrid`

## 使用与默认行为 · Usage and defaults

光标从首格开始，宿主验证整批编辑。选中单元格后按 Enter 编辑，Esc 取消。按住 Shift 选择区域，支持复制和粘贴。

Use numeric_columns([1]) to align quantities. Enter or F2 starts editing. Tab commits and advances, Shift+Tab goes back. A failed paste leaves all original values in place.

Edit a cell, then confirm or cancel the change.

[Gallery · data_grid](../../examples/gallery/suite.rs#L201) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("cells", cx, |w, cx| {
        DataGridState::new(["项目", "数量"], [["画板", "12"], ["图标", "32"]], w, cx)
    });
    div().w_full().h(px(158.)).child(
        DataGrid::new(&state)
            .numeric_columns([1])
            .with_size(ControlSize::Small)
            .disabled(false),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("cells", cx, |w, cx| {
        DataGridState::new(
            ["Project", "Quantity"],
            [["Artboard", "12"], ["Icon", "32"]],
            w,
            cx,
        )
    });
    div().w_full().h(px(158.)).child(
        DataGrid::new(&state)
            .numeric_columns([1])
            .with_size(ControlSize::Small)
            .disabled(false),
    )
}
```

</details>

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
