# DateTimePicker · 日期时间选择器

`elegant_ui::component::DateTimePicker`

## 使用与默认行为 · Usage and defaults

由日期实体提供初值和时间精度。选择截止日期后编辑时分，也可清空。

Set minute or second precision when creating the underlying calendar state.

Choose a date and a time down to the minute.

[Gallery · date_time_picker](../../examples/gallery/suite.rs#L215) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("date-time", cx, |w, cx| {
        DateTimePicker::state(TimePrecision::Minute, w, cx)
    });
    DateTimePicker::new(&state)
        .placeholder("日期与时间")
        .clearable(true)
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("date-time", cx, |w, cx| {
        DateTimePicker::state(TimePrecision::Minute, w, cx)
    });
    DateTimePicker::new(&state)
        .placeholder("Date and time")
        .clearable(true)
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn state( precision: TimePrecision, w: &mut Window, cx: &mut Context<'_, DatePickerState>, ) -> DatePickerState
pub fn new(state: &Entity<DatePickerState>) -> Self
pub fn placeholder(self, label: impl Into<SharedString>) -> Self
pub fn clearable(self, yes: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&DatePickerEvent, &mut Window, &mut App) + 'static, ) -> Self
```
