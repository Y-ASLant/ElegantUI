# DatePicker · 日期选择

`elegant_ui::component::DatePicker`

## 使用与默认行为 · Usage and defaults

Keep DatePickerState outside render. Use range state to collect two dates.

打开日历，切换月份并选取日期。

[Gallery · date](../../examples/gallery/patterns.rs#L167) · [API](../../API.md) · [Index](README.md)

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
