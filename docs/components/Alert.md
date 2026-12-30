# Alert · 内联提示

`elegant_ui::component::Alert`

## 使用与默认行为 · Usage and defaults

中性，关闭后由宿主移除。关闭提示，再点击下一条切换提示类型。

Inline message with optional title and close action. The parent controls visibility.

Compare severity levels and dismiss the message.

[Gallery · alert](../../examples/gallery/essentials.rs#L297) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "内联提示";
    let child = Alert::new("alert", text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Alert";
    let child = Alert::new("alert", text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium);
    child
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn with_variant(self, variant: AlertVariant) -> Self
pub fn info(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn warning(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn error(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn success(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self
pub fn title(self, value: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn banner(self, banner: bool) -> Self
pub fn visible(self, visible: bool) -> Self
```

## 事件 · Events

```text
pub fn on_close( self, close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
