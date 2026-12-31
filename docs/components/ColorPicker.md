# ColorPicker · 颜色选择器

`elegant_ui::component::ColorPicker`

## 使用与默认行为 · Usage and defaults

已提交颜色可为空，未选时使用占位。点击色块选择调色板颜色或输入十六进制颜色。

The committed color can be absent. Supply featured colors to match the active theme.

Select a color and preview the new swatch.

[Gallery · color](../../gallery/src/patterns.rs#L206) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
