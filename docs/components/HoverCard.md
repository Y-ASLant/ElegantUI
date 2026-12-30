# HoverCard · 悬停卡片

`elegant_ui::component::HoverCard`

## 使用与默认行为 · Usage and defaults

等待悬停，触发器和内容分别配置。悬停在成员名上 250 毫秒，移入卡片即可切换关注状态。移出后延迟关闭。

Configure independent opening and closing delays. Keep important commands accessible by keyboard.

Hover over a profile for more information.

[Gallery · hover_card](../../examples/gallery/general.rs#L205) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    HoverCard::new("member")
        .open_delay(std::time::Duration::from_millis(250))
        .trigger(Button::new("profile").label("林晓"))
        .content(|_, _, _| div().p_3().child("产品设计师"))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    HoverCard::new("member")
        .open_delay(std::time::Duration::from_millis(250))
        .trigger(Button::new("profile").label("Xiao Lin"))
        .content(|_, _, _| div().p_3().child("Product designer"))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> HoverCard
pub fn anchor(self, anchor: impl Into<Anchor>) -> HoverCard
pub fn trigger<T>(self, trigger: T) -> HoverCard where T: IntoElement + 'static,
pub fn trigger_style(self, style: StyleRefinement) -> HoverCard
pub fn content<F, E>(self, content: F) -> HoverCard where F: Fn(&mut HoverCardState, &mut Window, &mut Context<'_, HoverCardState>) -> E + 'static, E: IntoElement + 'static,
pub fn open_delay(self, duration: Duration) -> HoverCard
pub fn close_delay(self, duration: Duration) -> HoverCard
pub fn appearance(self, appearance: bool) -> HoverCard
```

## 事件 · Events

```text
pub fn on_open_change<F>(self, callback: F) -> HoverCard where F: Fn(&bool, &mut Window, &mut App) + 'static,
```
