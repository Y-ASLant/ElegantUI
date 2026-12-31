# Carousel · 轮播

`elegant_ui::component::Carousel`

## 使用与默认行为 · Usage and defaults

由状态保存当前页，宿主提供页面。点击箭头或圆点切换，聚焦后可用左右键、Home 和 End 导航。

The selected index determines which page is visible. Preserve the state across renders.

Move through the slides with the controls or keyboard.

[Gallery · carousel](../../gallery/src/advanced.rs#L613) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
