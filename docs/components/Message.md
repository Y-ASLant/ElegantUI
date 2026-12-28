# Message · 消息

`elegant_ui::component::Message`

## 使用与默认行为 · Usage and defaults

Compose author, avatar, content and footer. The host owns message identity.

切换发送者，头像、作者、正文和发送方向随之更新。

[Gallery · message](../../examples/gallery/communication.rs#L129) · [API](../../API.md) · [Index](README.md)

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
