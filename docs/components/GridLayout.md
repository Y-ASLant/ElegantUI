# GridLayout · 自由网格

`elegant_ui::component::GridLayout`

## 使用与默认行为 · Usage and defaults

从布局实体读取区域与选中项。拖动卡片重新排列，拖右下角调整尺寸，或使用键盘移动。点击还原重置布局。

The host applies changes to pane positions and dimensions. Respect minimum dimensions.

Move and resize tiles, then restore the initial arrangement.

[Gallery · grid_layout](../../examples/gallery/advanced.rs#L395) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("tiles", cx, |_, cx| {
        GridLayoutState::new(cx)
            .cols(2)
            .draggable(true)
            .resizable(true)
            .default_areas([
                GridArea::new("a").col(0).row(0),
                GridArea::new("b").col(1).row(0),
            ])
    });
    div()
        .w_full()
        .h(px(156.))
        .child(GridLayout::new("grid", &state).row_height(px(64.)).items([
            GridItem::new("a").child("项目"),
            GridItem::new("b").child("进度"),
        ]))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("tiles", cx, |_, cx| {
        GridLayoutState::new(cx)
            .cols(2)
            .draggable(true)
            .resizable(true)
            .default_areas([
                GridArea::new("a").col(0).row(0),
                GridArea::new("b").col(1).row(0),
            ])
    });
    div()
        .w_full()
        .h(px(156.))
        .child(GridLayout::new("grid", &state).row_height(px(64.)).items([
            GridItem::new("a").child("Project"),
            GridItem::new("b").child("Progress"),
        ]))
}
```

</details>

Traits · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>, state: &Entity<GridLayoutState>) -> Self
pub fn row_height(self, px_height: Pixels) -> Self
pub fn gap(self, gap: Pixels) -> Self
pub fn item(self, item: GridItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = GridItem>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&GridLayoutEvent, &mut Window, &mut App) + 'static, ) -> Self
```
