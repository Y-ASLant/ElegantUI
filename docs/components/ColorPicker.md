# ColorPicker · 颜色选择器

`elegant_ui::component::ColorPicker`

## 使用与默认行为 · Usage and defaults

The committed color can be absent. Supply featured colors to match the active theme.

点击色块选择调色板颜色或输入十六进制颜色。

[Gallery · color](../../examples/gallery/patterns.rs#L193) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn new(state: &Entity<ColorPickerState>) -> Self
pub fn featured_colors(self, colors: Vec<Hsla>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn anchor(self, anchor: Anchor) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&ColorPickerEvent, &mut Window, &mut App) + 'static, ) -> Self
```
