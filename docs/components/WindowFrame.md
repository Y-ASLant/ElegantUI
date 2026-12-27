# WindowFrame · 窗口标题栏

`elegant_ui::component::WindowFrame`

## 使用与默认行为 · Usage and defaults

Choose Card (default), Separated or Integrated. Use WindowChrome for per-window overrides. The host owns persistence and platform window options.

打开独立窗口预览三种 Fluent 样式，拖动标题栏或使用系统窗口按钮。

[Gallery · caption](../../examples/gallery/patterns.rs#L359) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn chrome(self, chrome: impl Into<WindowChrome>) -> Self
pub fn title_bar(self, title: impl IntoElement) -> Self
pub fn title_bar_actions(self, actions: impl IntoElement) -> Self
pub fn sidebar(self, sidebar: impl IntoElement) -> Self
pub fn content(self, content: impl IntoElement) -> Self
pub fn show_maximize(self, show: bool) -> Self
```
