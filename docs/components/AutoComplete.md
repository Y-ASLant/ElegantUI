# AutoComplete · 自动补全

`elegant_ui::component::AutoComplete`

## 使用与默认行为 · Usage and defaults

The host supplies suggestions. Changes start queries and confirmation accepts a match.

输入前缀等待异步匹配。使用上下方向键选择，回车确认。

[Gallery · auto_complete](../../examples/gallery/suite.rs#L288) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(input: &Entity<InputState>) -> Self
pub fn placeholder(self, value: impl Into<SharedString>) -> Self
pub fn item(self, item: impl Into<SharedString>) -> Self
pub fn items( self, items: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
