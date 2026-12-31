# Timeline · 事件时间线

`elegant_ui::component::Timeline`

## 使用与默认行为 · Usage and defaults

初始折叠，展开键由宿主维护。点击事件标题展开状态说明，可同时查看多个阶段。

Items start collapsed unless expanded keys are supplied. Use timestamps and semantic status variants.

Expand an event to inspect its details.

[Gallery · event_timeline](../../gallery/src/suite.rs#L364) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
