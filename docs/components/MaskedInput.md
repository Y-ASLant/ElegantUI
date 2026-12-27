# MaskedInput · 掩码输入框

`elegant_ui::component::MaskedInput`

## 使用与默认行为 · Usage and defaults

Pass the input pattern to state once. Kit handles separators, selection and undo.

输入两位字母与四位数字，分隔符自动补全。

[Gallery · masked_input](../../examples/gallery/suite.rs#L228) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn state( mask: &str, w: &mut Window, cx: &mut Context<'_, InputState>, ) -> InputState
pub fn new(state: &Entity<InputState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
