# StatusPill · 状态标签

`elegant_ui::component::StatusPill`

## 使用与默认行为 · Usage and defaults

Neutral by default. Use button to make the entire rounded face interactive.

用文字和不同颜色的指示点区分状态。

[Gallery · pill](../../examples/gallery/samples.rs#L1746) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(label: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn button(self, id: impl Into<ElementId>) -> Button
```
