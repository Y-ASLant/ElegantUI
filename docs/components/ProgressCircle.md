# ProgressCircle · 环形进度

`elegant_ui::component::ProgressCircle`

## 使用与默认行为 · Usage and defaults

Set a percentage from zero to 100 or use loading(true) for indeterminate work. Provide an accessibility label. Set a larger size when displaying text inside the ring.

每次推进 20%，到达 100% 后可重置。

[Gallery · progress_circle](../../examples/gallery/families.rs#L281) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> ProgressCircle
pub fn loading(self, loading: bool) -> ProgressCircle
pub fn color(self, color: impl Into<Hsla>) -> ProgressCircle
pub fn value(self, value: f32) -> ProgressCircle
pub fn accessibility_label( self, label: impl Into<SharedString>, ) -> ProgressCircle
pub fn accessibility_id(self, id: impl Into<SharedString>) -> ProgressCircle
```
