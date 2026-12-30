# Carousel · 轮播

`elegant_ui::component::Carousel`

## 使用与默认行为 · Usage and defaults

由状态保存当前页，宿主提供页面。点击箭头或圆点切换，聚焦后可用左右键、Home 和 End 导航。

The selected index determines which page is visible. Preserve the state across renders.

Move through the slides with the controls or keyboard.

[Gallery · carousel](../../examples/gallery/advanced.rs#L613) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("slides", cx, |_, _| {
        CarouselState::new(3).with_looping(true)
    });
    div().w_full().h(px(112.)).child(
        Carousel::new("gallery", &state)
            .children(["草稿", "审核", "发布"].map(|s| div().p_3().child(s))),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("slides", cx, |_, _| {
        CarouselState::new(3).with_looping(true)
    });
    div().w_full().h(px(112.)).child(
        Carousel::new("gallery", &state)
            .children(["Draft", "Review", "Release"].map(|s| div().p_3().child(s))),
    )
}
```

</details>

Traits · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn new(id: impl Into<ElementId>, state: &Entity<CarouselState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn child(self, item: impl IntoElement) -> Self
pub fn children<E: IntoElement>( self, items: impl IntoIterator<Item = E>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
```
