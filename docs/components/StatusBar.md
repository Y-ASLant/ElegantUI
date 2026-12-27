# StatusBar · 状态栏

`elegant_ui::component::StatusBar`

## 使用与默认行为 · Usage and defaults

Place current status and optional controls in separate slots.

点击右侧的连接状态切换离线和已连接。仅在当前会话生效。

[Gallery · status_bar](../../examples/gallery/general.rs#L236) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> StatusBar
pub fn left(self, child: impl IntoElement) -> StatusBar
pub fn right(self, child: impl IntoElement) -> StatusBar
```
