# Pagination · 分页

`elegant_ui::component::Pagination`

## 使用与默认行为 · Usage and defaults

由调用方提供当前页和总页数，边界箭头禁用。切换页码，点击省略号跳过一组页码。到达边界时禁用相应箭头。

Apply requested page changes in the host. Compact mode shows only previous and next controls.

Move between pages and inspect the first and last page states.

[Gallery · pagination](../../examples/gallery/controls.rs#L154) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
