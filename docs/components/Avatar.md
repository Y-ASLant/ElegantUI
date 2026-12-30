# Avatar · 头像

`elegant_ui::component::Avatar`

## 使用与默认行为 · Usage and defaults

无图像时回退到名称缩写，默认无状态点。点击头像切换用户，查看姓名缩写、默认头像和在线状态。

The name supplies fallback initials. Provide an optional image, status and activation handler.

See how a name or status appears when a photo is missing.

[Gallery · avatar](../../examples/gallery/controls.rs#L117) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample() -> impl IntoElement {
    let text = "Elegant UI";
    let child = Avatar::new("avatar")
        .name(text)
        .with_size(ControlSize::Medium)
        .disabled(false);
    child
}
```

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn placeholder(self, icon: impl Into<Icon>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn name(self, name: impl Into<SharedString>) -> Self
pub fn src(self, source: impl Into<ImageSource>) -> Self
pub fn status(self, status: Status) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
