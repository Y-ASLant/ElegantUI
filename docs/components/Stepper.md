# Stepper · 数字步进

`elegant_ui::component::Stepper`

## 使用与默认行为 · Usage and defaults

调用方给定初值与范围，越界时限制到端点，步长为一。长按箭头连续调整，或使用上下键和 Page Up、Page Down。

Pass inclusive limits and an initial integer. The default step is one. Use StepIndicator for a sequence of workflow steps.

Increase or decrease a bounded value.

[Gallery · stepper](../../gallery/src/inputs.rs#L169) · [API](../../API.md) · [Index](README.md)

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
    w.use_keyed_state("quantity", cx, |_, cx| {
        Stepper::new(5, 1..=100, cx)
            .with_size(ControlSize::Medium)
            .disabled(false)
    })
}
```

Traits · `Sizable` · `Disableable` · `Focusable`

## 构造与属性 · Construction and properties

```text
pub fn new( value: i32, limits: RangeInclusive<i32>, cx: &mut Context<'_, Self>, ) -> Self
pub fn unit(self, text: impl Into<SharedString>) -> Self
pub fn step(self, delta: i32) -> Self
pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<'_, Self>)
pub fn value(&self) -> i32
pub fn set_value(&mut self, value: i32, cx: &mut Context<'_, Self>)
```
