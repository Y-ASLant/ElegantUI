# Form · 表单

`elegant_ui::component::Form`

## 使用与默认行为 · Usage and defaults

Add fields in reading order. Submit actions are separate from field changes.

留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

[Gallery · form](../../examples/gallery/essentials.rs#L187) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn vertical(id: impl Into<ElementId>) -> Self
pub fn layout(self, layout: Axis) -> Self
pub fn label_text_size(self, size: Rems) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn horizontal(self, label_width: Pixels) -> Self
pub fn label_layout(self, axis: Axis) -> Self
pub fn label_width(self, width: Pixels) -> Self
pub fn children(self, fields: impl IntoIterator<Item = FormField>) -> Self
pub fn columns(self, count: usize) -> Self
pub fn child(self, field: FormField) -> Self
pub fn field( self, label: impl Into<SharedString>, control: impl IntoElement, ) -> Self
pub fn footer(self, view: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_submit( self, label: impl Into<SharedString>, submit: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
```
