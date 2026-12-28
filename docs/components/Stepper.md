# Stepper · 数字步进

`elegant_ui::component::Stepper`

## 使用与默认行为 · Usage and defaults

Pass inclusive limits and an initial integer. The default step is one. Use StepIndicator for a sequence of workflow steps.

长按箭头连续调整，或使用上下键和 Page Up、Page Down。

[Gallery · stepper](../../examples/gallery/inputs.rs#L143) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `Focusable`

## 构造与属性 · Construction and properties

```text
pub fn new( value: i32, limits: RangeInclusive<i32>, cx: &mut Context<'_, Self>, ) -> Self
pub fn unit(self, text: impl Into<SharedString>) -> Self
pub fn step(self, delta: i32) -> Self
pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<'_, Self>)
pub fn value(&self) -> i32
pub fn set_value(&mut self, value: i32, cx: &mut Context<'_, Self>)
```
