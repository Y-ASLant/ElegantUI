# MessageScroller · 消息滚动

`elegant_ui::component::MessageScroller`

## 使用与默认行为 · Usage and defaults

Manage history loading and tail following separately.

向上滚动后追加消息，观察阅读位置。使用回到底部按钮继续跟随最新消息。

[Gallery · message_scroller](../../examples/gallery/communication.rs#L172) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new<E>( id: impl Into<ElementId>, state: Entity<MessageScrollerState>, renderer: impl FnMut(usize, &mut Window, &mut App) -> E + 'static, ) -> MessageScrollerwhere E: IntoElement,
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
