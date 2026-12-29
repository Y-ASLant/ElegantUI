# LiveRegion · 动态播报

`elegant_ui::component::LiveRegion`

## 使用与默认行为 · Usage and defaults

Publish concise changes to assistive technology without moving focus.

点击新增提醒。内容变化会通过无障碍树通知屏幕阅读器，不转移焦点。

[Gallery · live_region](../../examples/gallery/general.rs#L265) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

## 构造与属性 · Construction and properties

```text
pub fn new( id: impl Into<ElementId>, text: impl Into<SharedString>, ) -> LiveRegion
pub fn assertive(self) -> LiveRegion
```
