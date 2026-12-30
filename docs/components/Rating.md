# Rating · 评分

`elegant_ui::component::Rating`

## 使用与默认行为 · Usage and defaults

初值为零，未选中星标。移入星星预览分值，单击或使用键盘更改评分。

Starts at zero out of five. The maximum is at least one. Store the requested rating in the host and pass it back through value.

Preview a rating on hover and confirm with the keyboard or pointer.

[Gallery · rating](../../examples/gallery/general.rs#L298) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    rating: usize,
    changed: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let child = Rating::new("score")
        .value(rating)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
    child
}
```

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn value(self, value: usize) -> Self
pub fn max(self, max: usize) -> Self
pub fn color(self, color: Hsla) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
```
