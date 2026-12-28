# Attachment · 附件

`elegant_ui::component::Attachment`

## 使用与默认行为 · Usage and defaults

Supply upload state, progress, retry and removal handlers. No network access is implied.

预览失败、重试、进度和完成状态。点击移除后可还原，不访问磁盘。

[Gallery · attachment](../../examples/gallery/communication.rs#L49) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn tooltip(self, text: impl Into<SharedString>) -> Self
pub fn axis(self, axis: Axis) -> Self
pub fn actions(self, actions: AttachmentActions) -> Self
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn content(self, content: AttachmentContent) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn description(self, text: impl Into<SharedString>) -> Self
pub fn media(self, media: AttachmentMedia) -> Self
pub fn status(self, status: AttachmentStatus) -> Self
pub fn progress(self, percent: f32) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_retry( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_remove( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
