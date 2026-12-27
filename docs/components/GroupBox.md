# GroupBox · 分组框

`elegant_ui::component::GroupBox`

## 使用与默认行为 · Usage and defaults

Keep grouped controls in a titled container and choose a visual variant.

切换自动同步。外框为标题和一组相关控件提供边界。

[Gallery · group_box](../../examples/gallery/general.rs#L124) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> GroupBox
pub fn id(self, id: impl Into<ElementId>) -> GroupBox
pub fn title(self, title: impl IntoElement) -> GroupBox
pub fn title_style(self, style: StyleRefinement) -> GroupBox
pub fn content_style(self, style: StyleRefinement) -> GroupBox
pub fn footer(self, footer: impl IntoElement) -> GroupBox
```
