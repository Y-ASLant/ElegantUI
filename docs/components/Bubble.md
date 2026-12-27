# Bubble · 消息气泡

`elegant_ui::component::Bubble`

## 使用与默认行为 · Usage and defaults

Configure direction and presentation independently of the underlying message model.

切换收到和发出的气泡，观察对齐方向和背景。

[Gallery · bubble](../../examples/gallery/communication.rs#L95) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> Bubble
pub fn alignment(self, alignment: MessageAlignment) -> Bubble
pub fn with_variant(self, variant: BubbleVariant) -> Bubble
pub fn content(self, content: BubbleContent) -> Bubble
pub fn reactions(self, reactions: BubbleReactions) -> Bubble
```
