# Separator · 分隔线

`elegant_ui::component::Separator`

## 使用与默认行为 · Usage and defaults

Choose orientation and optional caption. Treat it as decorative unless it carries information.

切换带文字的实线与虚线。也支持垂直分隔线。

[Gallery · separator](../../examples/gallery/general.rs#L75) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn vertical() -> Separator
pub fn horizontal() -> Separator
pub fn vertical_dashed() -> Separator
pub fn horizontal_dashed() -> Separator
pub fn label(self, label: impl Into<SharedString>) -> Separator
pub fn color(self, color: impl Into<Hsla>) -> Separator
pub fn dashed(self) -> Separator
```
