# LiveRegion · 动态播报

`elegant_ui::component::LiveRegion`

## 使用与默认行为 · Usage and defaults

由宿主发布可访问消息，不转移焦点。点击新增提醒。内容变化会通过无障碍树通知屏幕阅读器，不转移焦点。

Publish concise changes to assistive technology without moving focus.

Add a reminder to announce a change without moving focus.

[Gallery · live_region](../../gallery/src/general.rs#L278) · [API](../../API.md) · [Index](README.md)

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
    let count = w.use_keyed_state("notices", cx, |_, _| 0usize);
    let label = format!("共 {} 条提醒", count.read(cx));
    div()
        .flex()
        .gap_2()
        .child(Button::new("add").label("新增").on_click(move |_, w, cx| {
            count.update(cx, |n, _| *n += 1);
            w.refresh();
        }))
        .child(LiveRegion::new("updates", label))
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
    let count = w.use_keyed_state("notices", cx, |_, _| 0usize);
    let label = format!("Reminders · {}", count.read(cx));
    div()
        .flex()
        .gap_2()
        .child(Button::new("add").label("Add").on_click(move |_, w, cx| {
            count.update(cx, |n, _| *n += 1);
            w.refresh();
        }))
        .child(LiveRegion::new("updates", label))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new( id: impl Into<ElementId>, text: impl Into<SharedString>, ) -> LiveRegion
pub fn assertive(self) -> LiveRegion
```
