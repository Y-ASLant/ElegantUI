# VirtualList · 虚拟列表

`elegant_ui::component::VirtualList`

## 使用与默认行为 · Usage and defaults

行高由宿主给定，按视口构造行。滚动浏览一万行不同高度的记录。可直接跳到开头或末尾，点击行选中。

Supply row sizes and render only the requested index range.

Scroll 10,000 rows or jump to either end of the list.

[Gallery · virtual_list](../../examples/gallery/controls.rs#L476) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let sizes = w
        .use_keyed_state("sizes", cx, |_, _| {
            std::rc::Rc::new(
                (0..10_000)
                    .map(|i| kit::size(px(0.), px(if i % 5 == 0 { 32. } else { 24. })))
                    .collect::<Vec<_>>(),
            )
        })
        .read(cx)
        .clone();
    div().w_full().h(px(140.)).child(VirtualList::new(
        "records",
        cx.entity(),
        sizes.clone(),
        move |_, i, _, _| div().h(sizes[i].height).child(format!("记录 {:05}", i + 1)),
    ))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let sizes = w
        .use_keyed_state("sizes", cx, |_, _| {
            std::rc::Rc::new(
                (0..10_000)
                    .map(|i| kit::size(px(0.), px(if i % 5 == 0 { 32. } else { 24. })))
                    .collect::<Vec<_>>(),
            )
        })
        .read(cx)
        .clone();
    div().w_full().h(px(140.)).child(VirtualList::new(
        "records",
        cx.entity(),
        sizes.clone(),
        move |_, i, _, _| {
            div()
                .h(sizes[i].height)
                .child(format!("Record {:05}", i + 1))
        },
    ))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new<V: Render, R: IntoElement>( id: impl Into<ElementId>, owner: Entity<V>, sizes: Rc<Vec<Size<Pixels>>>, render: impl Fn(&mut V, usize, &mut Window, &mut Context<'_, V>) -> R + 'static, ) -> Self
pub fn track_scroll(self, handle: &VirtualListScrollHandle) -> Self
```
