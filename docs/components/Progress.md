# Progress · 进度条

`elegant_ui::component::Progress`

## 使用与默认行为 · Usage and defaults

Values are clamped to 0 through 100. Indeterminate movement follows the motion preference.

逐步增加进度，或切换到不确定进度，观察扫动和减少动效时的表现。

[Gallery · progress](../../examples/gallery/essentials.rs#L309) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn loading(self, value: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn value(self, value: f32) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn indeterminate(self, enabled: bool) -> Self
pub fn variant(self, status: Status) -> Self
```
