# RadioGroup · 单选框

`elegant_ui::component::RadioGroup`

## 使用与默认行为 · Usage and defaults

Groups radio controls for keyboard traversal. Keep related options in one group.

选择显示密度，使用方向键切换选项。禁用项会被跳过。

[Gallery · radio](../../examples/gallery/essentials.rs#L99) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> RadioGroup
pub fn axis(self, axis: Axis) -> RadioGroup
```
