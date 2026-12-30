# ColorPicker · 颜色选择器

`elegant_ui::component::ColorPicker`

## 使用与默认行为 · Usage and defaults

已提交颜色可为空，未选时使用占位。点击色块选择调色板颜色或输入十六进制颜色。

The committed color can be absent. Supply featured colors to match the active theme.

Select a color and preview the new swatch.

[Gallery · color](../../examples/gallery/patterns.rs#L206) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("paint", cx, ColorPickerState::new);
    ColorPicker::new(&state)
        .label("强调色")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("paint", cx, ColorPickerState::new);
    ColorPicker::new(&state)
        .label("Accent")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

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
