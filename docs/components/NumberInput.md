# NumberInput · 数字输入框

`elegant_ui::component::NumberInput`

## 使用与默认行为 · Usage and defaults

Pass inclusive bounds, step and precision to state. An empty edit is reported as None.

范围 0 到 120，步长 0.25，可编辑两位小数。

[Gallery · number_input](../../examples/gallery/suite.rs#L276) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("amount", cx, |w, cx| {
        NumberInput::state(0.0..=120., 0.25, 2, w, cx).default_value("12.50")
    });
    NumberInput::new(&state)
        .unit("px")
        .label("间距")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn prefix(self, content: impl IntoElement) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn stepper(self, enabled: bool) -> Self
pub fn suffix(self, content: impl IntoElement) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn state( range: RangeInclusive<f64>, step: f64, decimals: usize, w: &mut Window, cx: &mut Context<'_, InputState>, ) -> InputState
pub fn new(state: &Entity<InputState>) -> Self
pub fn unit(self, unit: impl Into<SharedString>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&Option<f64>, &mut Window, &mut App) + 'static, ) -> Self
```
