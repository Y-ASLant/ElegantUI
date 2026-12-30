# Attachment · 附件

`elegant_ui::component::Attachment`

## 使用与默认行为 · Usage and defaults

默认已完成，失败时可提供重试。预览失败、重试、进度和完成状态。点击移除后可还原，不访问磁盘。

Supply upload state, progress, retry and removal handlers. No network access is implied.

Preview an upload, failure and retry using local state.

[Gallery · attachment](../../examples/gallery/communication.rs#L51) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Attachment::new("report")
        .label("报告.pdf")
        .description("1.2 MB")
        .with_size(ControlSize::Medium)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Attachment::new("report")
        .label("Report.pdf")
        .description("1.2 MB")
        .with_size(ControlSize::Medium)
}
```

</details>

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
