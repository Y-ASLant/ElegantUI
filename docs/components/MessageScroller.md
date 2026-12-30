# MessageScroller · 消息滚动

`elegant_ui::component::MessageScroller`

## 使用与默认行为 · Usage and defaults

滚动位置、尾随和历史加载由状态管理。向上滚动后追加消息，观察阅读位置。使用回到底部按钮继续跟随最新消息。

Manage history loading and tail following separately.

Scroll the conversation and return to recent messages.

[Gallery · message_scroller](../../examples/gallery/communication.rs#L178) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("thread", cx, |_, cx| {
        MessageScrollerState::new(100, cx).with_uniform_item_height(px(32.))
    });
    div()
        .w_full()
        .h(px(126.))
        .child(MessageScroller::new("history", state, |i, _, _| {
            div().h(px(32.)).child(format!("第 {} 条消息", i + 1))
        }))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("thread", cx, |_, cx| {
        MessageScrollerState::new(100, cx).with_uniform_item_height(px(32.))
    });
    div()
        .w_full()
        .h(px(126.))
        .child(MessageScroller::new("history", state, |i, _, _| {
            div().h(px(32.)).child(format!("Message {}", i + 1))
        }))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new<E>( id: impl Into<ElementId>, state: Entity<MessageScrollerState>, renderer: impl FnMut(usize, &mut Window, &mut App) -> E + 'static, ) -> MessageScroller where E: IntoElement,
pub fn scrollbar(self, scrollbar: bool) -> MessageScroller
pub fn jump_button(self, jump_button: bool) -> MessageScroller
pub fn with_jump_button_label( self, label: impl Into<SharedString>, ) -> MessageScroller
pub fn with_content_style(self, style: StyleRefinement) -> MessageScroller
pub fn with_list_style(self, style: StyleRefinement) -> MessageScroller
pub fn with_row_style(self, style: StyleRefinement) -> MessageScroller
pub fn with_jump_button_style(self, style: StyleRefinement) -> MessageScroller
pub fn with_jump_button_renderer( self, renderer: impl FnOnce(Button) -> Button + 'static, ) -> MessageScroller
pub fn with_jump_button_transition(self, duration: Duration) -> MessageScroller
pub fn with_bottom_fade(self, color: impl Into<Hsla>) -> MessageScroller
```
