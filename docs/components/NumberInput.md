# NumberInput · 数字输入框

`elegant_ui::component::NumberInput`

## 使用与默认行为 · Usage and defaults

由实体决定范围、精度和初值，清空时报告 None。范围 0 到 120，步长 0.25，可编辑两位小数。

Pass inclusive bounds, step and precision to state. An empty edit is reported as None.

Use arrows or type a bounded decimal value.

[Gallery · number_input](../../gallery/src/suite.rs#L283) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("amount", cx, |w, cx| {
        NumberInput::state(0.0..=120., 0.25, 2, w, cx).default_value("12.50")
    });
    NumberInput::new(&state)
        .unit("px")
        .label("Gap")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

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
