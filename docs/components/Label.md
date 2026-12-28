# Label · 字段标签

`elegant_ui::component::Label`

## 使用与默认行为 · Usage and defaults

Plain text by default. Connect the target focus handle for keyboard and pointer activation.

点击必填标签，让关联的输入框获得焦点。

[Gallery · label](../../examples/gallery/essentials.rs#L225) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<SharedString>) -> Self
pub fn secondary(self, value: impl Into<SharedString>) -> Self
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn masked(self, masked: bool) -> Self
pub fn highlights(self, query: impl Into<HighlightsMatch>) -> Self
pub fn required(self, required: bool) -> Self
pub fn selectable(self, selectable: bool) -> Self
pub fn for_control(self, handle: &FocusHandle) -> Self
```
