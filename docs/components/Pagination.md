# Pagination · 分页

`elegant_ui::component::Pagination`

## 使用与默认行为 · Usage and defaults

由调用方提供当前页和总页数，边界箭头禁用。切换页码，点击省略号跳过一组页码。到达边界时禁用相应箭头。

Apply requested page changes in the host. Compact mode shows only previous and next controls.

Move between pages and inspect the first and last page states.

[Gallery · pagination](../../gallery/src/controls.rs#L154) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("page", cx, |_, _| 1usize);
    let current = *state.read(cx);
    Pagination::new("pages", current, 8)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
```

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn current_page(self, page: usize) -> Self
pub fn total_pages(self, total: usize) -> Self
pub fn compact(self) -> Self
pub fn new(id: impl Into<ElementId>, page: usize, total: usize) -> Self
pub fn visible_pages(self, count: usize) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
```
