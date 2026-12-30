# Popover · 浮层

`elegant_ui::component::Popover`

## 使用与默认行为 · Usage and defaults

默认关闭，显式 open 时由宿主控制。点击按钮打开浮层，切换其中的开关。按 Esc 或点击外部关闭。

Content is built lazily. An explicit open flag makes the popover controlled. A custom trigger should implement Selectable and Disableable.

Open supporting information and dismiss it with Escape.

[Gallery · popover](../../examples/gallery/essentials.rs#L390) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Popover::new("details")
        .label("查看提示")
        .child("按 Esc 关闭")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Popover::new("details")
        .label("View tip")
        .child("Press Esc to close")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn trigger<T: Selectable + Disableable + IntoElement + 'static>( self, trigger: T, ) -> Self
pub fn trigger_style(self, style: StyleRefinement) -> Self
pub fn arrow(self, enabled: bool) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn icon(self, glyph: impl Into<SharedString>) -> Self
pub fn width(self, width: Pixels) -> Self
pub fn anchor(self, anchor: Anchor) -> Self
pub fn offset(self, offset: Pixels) -> Self
pub fn boundary(self, boundary: Bounds<Pixels>) -> Self
pub fn mouse_button(self, button: MouseButton) -> Self
pub fn track_focus(self, handle: &FocusHandle) -> Self
pub fn default_open(self, open: bool) -> Self
pub fn overlay_closable(self, closable: bool) -> Self
pub fn open(self, open: bool) -> Self
pub fn content<E: IntoElement>( self, render: impl FnOnce(&mut PopoverState, &mut Window, &mut Context<'_, PopoverState>) -> E + 'static, ) -> Self
pub fn child(self, child: impl IntoElement + 'static) -> Self
```

## 事件 · Events

```text
pub fn on_open_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
