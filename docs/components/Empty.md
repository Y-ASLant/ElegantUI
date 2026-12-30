# Empty · 空状态

`elegant_ui::component::Empty`

## 使用与默认行为 · Usage and defaults

使用本地化默认标题，说明和操作可选。点击新建显示第一条记录，移除后返回空状态。

Supply a title and optionally a description, icon and recovery action.

Show a message and the next available action when there is no data.

[Gallery · empty_state](../../examples/gallery/controls.rs#L244) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "暂无内容";
    let child = Empty::new("empty")
        .title(text)
        .with_size(ControlSize::Medium);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "No content";
    let child = Empty::new("empty")
        .title(text)
        .with_size(ControlSize::Medium);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn header(self, header: EmptyHeader) -> Self
pub fn content(self, content: EmptyContent) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn title(self, title: impl Into<SharedString>) -> Self
pub fn description(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn action(self, action: impl IntoElement) -> Self
```
