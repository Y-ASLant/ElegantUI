# FormField · 表单

`elegant_ui::component::FormField`

## 使用与默认行为 · Usage and defaults

Pair an accessible label with a child control. Keep validation errors with the field.

留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

[Gallery · form](../../examples/gallery/essentials.rs#L187) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> Field
pub fn label(self, label: impl Into<FieldBuilder>) -> Field
pub fn label_indent(self, indent: bool) -> Field
pub fn label_fn<F, E>(self, label: F) -> Fieldwhere E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn description(self, description: impl Into<FieldBuilder>) -> Field
pub fn description_fn<F, E>(self, description: F) -> Fieldwhere E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn error(self, error: impl Into<SharedString>) -> Field
pub fn visible(self, visible: bool) -> Field
pub fn required(self, required: bool) -> Field
pub fn items_start(self) -> Field
pub fn items_end(self) -> Field
pub fn items_center(self) -> Field
pub fn col_span(self, col_span: u16) -> Field
pub fn col_start(self, col_start: i16) -> Field
pub fn col_end(self, col_end: i16) -> Field
```
