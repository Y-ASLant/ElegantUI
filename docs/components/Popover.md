# Popover · 浮层

`elegant_ui::component::Popover`

## 使用与默认行为 · Usage and defaults

Content is built lazily. An explicit open flag makes the popover controlled. A custom trigger should implement Selectable and Disableable.

点击按钮打开浮层，切换其中的开关。按 Esc 或点击外部关闭。

[Gallery · popover](../../examples/gallery/essentials.rs#L366) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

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
