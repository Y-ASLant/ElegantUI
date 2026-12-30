# Tag · 标签

`elegant_ui::component::Tag`

## 使用与默认行为 · Usage and defaults

中性，未提供操作时没有移除行为。点击标签上的关闭按钮移除标签。点击还原恢复所有标签。

Stable ID and optional removal action. Handle removal in the parent collection.

Compare status colors and remove a tag.

[Gallery · tag](../../examples/gallery/essentials.rs#L428) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "标签";
    let child = Tag::new("tag")
        .label(text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium)
        .disabled(false);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Tag";
    let child = Tag::new("tag")
        .label(text)
        .variant(Status::Success)
        .with_size(ControlSize::Medium)
        .disabled(false);
    child
}
```

</details>

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn primary(id: impl Into<ElementId>) -> Self
pub fn secondary(id: impl Into<ElementId>) -> Self
pub fn success(id: impl Into<ElementId>) -> Self
pub fn warning(id: impl Into<ElementId>) -> Self
pub fn info(id: impl Into<ElementId>) -> Self
pub fn danger(id: impl Into<ElementId>) -> Self
pub fn custom( id: impl Into<ElementId>, color: Hsla, foreground: Hsla, border: Hsla, ) -> Self
pub fn with_variant(self, variant: TagVariant) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn outline(self) -> Self
pub fn rounded(self, radius: Pixels) -> Self
pub fn rounded_full(self) -> Self
```

## 事件 · Events

```text
pub fn on_remove( self, remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
