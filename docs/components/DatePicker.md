# DatePicker · 日期选择

`elegant_ui::component::DatePicker`

## 使用与默认行为 · Usage and defaults

由日期实体决定单日或范围，未选时显示占位。打开日历，切换月份并选取日期。

Keep DatePickerState outside render. Use range state to collect two dates.

Pick or clear a calendar date.

[Gallery · date](../../examples/gallery/patterns.rs#L180) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
