# Message · 消息

`elegant_ui::component::Message`

## 使用与默认行为 · Usage and defaults

Compose author, avatar, content and footer. The host owns message identity.

切换发送者，头像、作者、正文和发送方向随之更新。

[Gallery · message](../../examples/gallery/communication.rs#L129) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Message::new("latest").author("小雅").content("更新已保存")
}
```

## 构造与属性 · Construction and properties

```text
pub fn role(self, role: impl Into<RoleOverride>) -> Self
pub fn with_stack_style(self, style: StyleRefinement) -> Self
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn header(self, header: MessageHeader) -> Self
pub fn avatar_slot(self, avatar: MessageAvatar) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn author(self, name: impl Into<SharedString>) -> Self
pub fn avatar(self, avatar: impl IntoElement) -> Self
pub fn content(self, body: impl IntoElement) -> Self
pub fn footer(self, footer: impl IntoElement) -> Self
pub fn alignment(self, alignment: MessageAlignment) -> Self
pub fn variant(self, variant: BubbleVariant) -> Self
```
