# Clipboard · 复制按钮

`elegant_ui::component::Clipboard`

## 使用与默认行为 · Usage and defaults

复制值由宿主提供，成功后暂时显示反馈。点击将 elegant-ui 写入剪贴板，复制成功后显示反馈。

Set a fixed value or compute it on demand. Activation changes the system clipboard.

Copy a value to the system clipboard.

[Gallery · clipboard](../../examples/gallery/general.rs#L190) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Clipboard::new("copy")
        .value("ElegantUI")
        .label("复制名称")
        .with_size(ControlSize::Medium)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Clipboard::new("copy")
        .value("ElegantUI")
        .label("Copy name")
        .with_size(ControlSize::Medium)
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn value(self, value: impl Into<SharedString>) -> Self
pub fn value_fn( self, f: impl Fn(&mut Window, &mut App) -> SharedString + 'static, ) -> Self
pub fn tooltip(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_copied( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
