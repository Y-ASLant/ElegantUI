# TabBar · 标签栏

`elegant_ui::component::TabBar`

## 使用与默认行为 · Usage and defaults

默认未指定选中索引，由宿主维护选项。切换或拖动标签调整顺序，当前选中项随同移动。

Keep a stable selected tab key even when dragging tabs into a different order.

Select, close and rearrange tabs.

[Gallery · tab_bar](../../examples/gallery/integrations.rs#L398) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("active", cx, |_, _| 0usize);
    let at = *state.read(cx);
    TabBar::new("tabs")
        .child(Tab::new().label("项目"))
        .child(Tab::new().label("历史"))
        .selected_index(at)
        .with_size(ControlSize::Medium)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("active", cx, |_, _| 0usize);
    let at = *state.read(cx);
    TabBar::new("tabs")
        .child(Tab::new().label("Project"))
        .child(Tab::new().label("History"))
        .selected_index(at)
        .with_size(ControlSize::Medium)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> TabBar
pub fn with_variant(self, variant: TabVariant) -> TabBar
pub fn pill(self) -> TabBar
pub fn outline(self) -> TabBar
pub fn segmented(self) -> TabBar
pub fn underline(self) -> TabBar
pub fn folder(self) -> TabBar
pub fn menu(self, menu: bool) -> TabBar
pub fn max_width(self, width: impl Into<Pixels>) -> TabBar
pub fn track_scroll(self, scroll_handle: &ScrollHandle) -> TabBar
pub fn prefix(self, prefix: impl IntoElement) -> TabBar
pub fn suffix(self, suffix: impl IntoElement) -> TabBar
pub fn children( self, children: impl IntoIterator<Item = impl Into<Tab>>, ) -> TabBar
pub fn child(self, child: impl Into<Tab>) -> TabBar
pub fn selected_index(self, index: usize) -> TabBar
pub fn last_empty_space(self, last_empty_space: impl IntoElement) -> TabBar
pub fn context_menu<F>(self, f: F) -> TabBar where F: Fn(usize, PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static,
```

## 事件 · Events

```text
pub fn on_click<F>(self, on_click: F) -> TabBar where F: Fn(&usize, &mut Window, &mut App) + 'static,
pub fn on_reorder<F>(self, on_reorder: F) -> TabBar where F: Fn(usize, usize, &mut Window, &mut App) + 'static,
```
