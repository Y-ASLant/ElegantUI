# Timeline · 事件时间线

`elegant_ui::component::Timeline`

## 使用与默认行为 · Usage and defaults

初始折叠，展开键由宿主维护。点击事件标题展开状态说明，可同时查看多个阶段。

Items start collapsed unless expanded keys are supplied. Use timestamps and semantic status variants.

Expand an event to inspect its details.

[Gallery · event_timeline](../../examples/gallery/suite.rs#L364) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("events", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    Timeline::new("history")
        .item(
            TimelineItem::new("build", "构建")
                .timestamp("09:12")
                .detail("已完成"),
        )
        .item(
            TimelineItem::new("ship", "发布")
                .timestamp("09:15")
                .detail("等待确认"),
        )
        .expanded(keys)
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("events", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    Timeline::new("history")
        .item(
            TimelineItem::new("build", "Build")
                .timestamp("09:12")
                .detail("Complete"),
        )
        .item(
            TimelineItem::new("ship", "Release")
                .timestamp("09:15")
                .detail("Awaiting confirmation"),
        )
        .expanded(keys)
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, item: TimelineItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = TimelineItem>) -> Self
pub fn expanded( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
