# TabBar · 标签栏

`elegant_ui::component::TabBar`

## 使用与默认行为 · Usage and defaults

默认未指定选中索引，由宿主维护选项。切换或拖动标签调整顺序，当前选中项随同移动。

Keep a stable selected tab key even when dragging tabs into a different order.

Select, close and rearrange tabs.

[Gallery · tab_bar](../../gallery/src/integrations.rs#L398) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
