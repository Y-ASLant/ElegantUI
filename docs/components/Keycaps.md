# Keycaps · 快捷键

`elegant_ui::component::Keycaps`

## 使用与默认行为 · Usage and defaults

Pass one string per key. Inactive and flash styling are optional.

用独立键帽展示组合键。按下这组快捷键可以聚焦画廊搜索。

[Gallery · keycaps](../../examples/gallery/samples.rs#L1913) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self
pub fn inactive(self, off: bool) -> Self
pub fn flash(self, value: f32) -> Self
```
