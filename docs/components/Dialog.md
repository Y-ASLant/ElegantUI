# Dialog · 窗口对话框

`elegant_ui::component::Dialog`

## 使用与默认行为 · Usage and defaults

Open a window-level dialog. Handle acceptance, Escape and focus restoration explicitly.

在普通 GPUI 视图的窗口层确认，关闭后显示通知。

[Gallery · window_dialog](../../examples/gallery/api.rs#L185) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new<E: IntoElement>( title: impl Into<SharedString>, body: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn footer<E: IntoElement>( self, draw: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn width(self, width: Pixels) -> Self
pub fn sheet(self) -> Self
pub fn close_on_outside(self, enabled: bool) -> Self
pub fn show(self, w: &mut Window, cx: &mut App) -> bool
```

## 事件 · Events

```text
pub fn on_enter(self, accept: impl Fn(&mut Window, &mut App) + 'static) -> Self
```
