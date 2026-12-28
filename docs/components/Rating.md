# Rating · 评分

`elegant_ui::component::Rating`

## 使用与默认行为 · Usage and defaults

Starts at zero out of five. The maximum is at least one. Store the requested rating in the host and pass it back through value.

移入星星预览分值，单击或使用键盘更改评分。

[Gallery · rating](../../examples/gallery/general.rs#L282) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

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
