# Bubble · 消息气泡

`elegant_ui::component::Bubble`

## 使用与默认行为 · Usage and defaults

由宿主配置内容与朝向。切换收到和发出的气泡，观察对齐方向和背景。

Configure direction and presentation independently of the underlying message model.

Change the alignment of a conversation bubble.

[Gallery · bubble](../../examples/gallery/communication.rs#L97) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Bubble::new().content(BubbleContent::new().child("可以开始了"))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Bubble::new().content(BubbleContent::new().child("Ready to start"))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new() -> Bubble
pub fn alignment(self, alignment: MessageAlignment) -> Bubble
pub fn with_variant(self, variant: BubbleVariant) -> Bubble
pub fn content(self, content: BubbleContent) -> Bubble
pub fn reactions(self, reactions: BubbleReactions) -> Bubble
```
