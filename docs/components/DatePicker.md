# DatePicker · 日期选择

`elegant_ui::component::DatePicker`

## 使用与默认行为 · Usage and defaults

由日期实体决定单日或范围，未选时显示占位。打开日历，切换月份并选取日期。

Keep DatePickerState outside render. Use range state to collect two dates.

Pick or clear a calendar date.

[Gallery · date](../../gallery/src/patterns.rs#L180) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("date", cx, DatePickerState::new);
    DatePicker::new(&state)
        .placeholder("选择日期")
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
    let state = w.use_keyed_state("date", cx, DatePickerState::new);
    DatePicker::new(&state)
        .placeholder("Choose date")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn appearance(self, visible: bool) -> Self
pub fn cleanable(self, enabled: bool) -> Self
pub fn new(state: &Entity<DatePickerState>) -> Self
pub fn placeholder(self, label: impl Into<SharedString>) -> Self
pub fn number_of_months(self, count: usize) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn presets(self, presets: impl IntoIterator<Item = DateRangePreset>) -> Self
pub fn clearable(self, enabled: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&DatePickerEvent, &mut Window, &mut App) + 'static, ) -> Self
```
