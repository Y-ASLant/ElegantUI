# DateTimePicker · 日期时间选择器

`elegant_ui::component::DateTimePicker`

## 使用与默认行为 · Usage and defaults

Set minute or second precision when creating the underlying calendar state.

选择截止日期后编辑时分，也可清空。

[Gallery · date_time_picker](../../examples/gallery/suite.rs#L208) · [API](../../API.md) · [Index](README.md)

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
