# Sheet · 多方向抽屉

`elegant_ui::component::Sheet`

## 使用与默认行为 · Usage and defaults

Attach a sheet to the current window. Choose placement and size in the host.

选择弹出方向，打开后可调整尺寸，使用遮罩或 Esc 关闭。

[Gallery · side_sheet](../../examples/gallery/integrations.rs#L337) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(_: &mut Window, cx: &mut App) -> Sheet
pub fn title(self, title: impl IntoElement + 'static) -> Sheet
pub fn footer(self, footer: impl IntoElement) -> Sheet
pub fn size(self, size: impl Into<DefiniteLength>) -> Sheet
pub fn resizable(self, resizable: bool) -> Sheet
pub fn overlay(self, overlay: bool) -> Sheet
pub fn overlay_closable(self, overlay_closable: bool) -> Sheet
```

## 事件 · Events

```text
pub fn on_close( self, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Sheet
```
