# InputGroup · 组合输入框

`elegant_ui::component::InputGroup`

## 使用与默认行为 · Usage and defaults

Use one InputGroupInput or InputGroupTextarea with a host-owned editing entity. Place addons at logical inline or block edges. Direct InputGroupButton children inherit disabled state.

编辑域名，协议前缀保持固定。点击清空可重新输入。

[Gallery · input_group](../../examples/gallery/families.rs#L140) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> InputGroup
pub fn input(self, input: impl Into<InputGroupControl>) -> InputGroup
pub fn addon(self, addon: InputGroupAddon) -> InputGroup
pub fn disabled(self, disabled: bool) -> InputGroup
pub fn readonly(self, readonly: bool) -> InputGroup
pub fn invalid(self, invalid: bool) -> InputGroup
pub fn aria_label(self, label: impl Into<SharedString>) -> InputGroup
pub fn accessibility_id(self, id: impl Into<SharedString>) -> InputGroup
```
