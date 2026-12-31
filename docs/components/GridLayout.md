# GridLayout · 自由网格

`elegant_ui::component::GridLayout`

## 使用与默认行为 · Usage and defaults

从布局实体读取区域与选中项。拖动卡片重新排列，拖右下角调整尺寸，或使用键盘移动。点击还原重置布局。

The host applies changes to pane positions and dimensions. Respect minimum dimensions.

Move and resize tiles, then restore the initial arrangement.

[Gallery · grid_layout](../../gallery/src/advanced.rs#L395) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
