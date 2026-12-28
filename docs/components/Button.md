# Button · 按钮

`elegant_ui::component::Button`

## 使用与默认行为 · Usage and defaults

Plain, medium and enabled. Loading suppresses duplicate activation. Give icon-only actions an accessible label.

主按钮强调关键操作，普通按钮用于次要操作。点击可查看反馈。

[Gallery · button](../../examples/gallery/samples.rs#L1728) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, glyph: impl Into<SharedString>) -> Self
pub fn icon_size(self, size: Pixels) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn tooltip(self, tip: impl Into<SharedString>) -> Self
pub fn preview_state(self, value: PreviewState) -> Self
pub fn corner_radius(self, value: Pixels) -> Self
pub fn accent(self, value: Hsla) -> Self
pub fn variant(self, tone: Tone) -> Self
pub fn loading(self, loading: bool) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
