# CommandItem · 命令面板

`elegant_ui::component::CommandItem`

## 使用与默认行为 · Usage and defaults

Keep a stable command key. Use label for filtering and child to render custom content. Disabled commands cannot be confirmed.

按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。

[Gallery · command](../../examples/gallery/advanced.rs#L290) · [API](../../API.md) · [Index](README.md)

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn child<E: IntoElement>( self, build: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: &str) -> Self
pub fn keywords( self, values: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn checked(self, value: bool) -> Self
pub fn action(self, action: Box<dyn Action>) -> Self
```
