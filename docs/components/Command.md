# Command · 命令面板

`elegant_ui::component::Command`

## 使用与默认行为 · Usage and defaults

Moving the selection does not execute a command. Use the confirm handler to run it.

按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。

[Gallery · command](../../examples/gallery/advanced.rs#L287) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<CommandState>) -> Self
pub fn item(self, item: CommandItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = CommandItem>) -> Self
pub fn group( self, title: impl Into<SharedString>, items: impl IntoIterator<Item = CommandItem>, ) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn height(self, value: Pixels) -> Self
pub fn max_height(self, value: Pixels) -> Self
```

## 事件 · Events

```text
pub fn on_query(self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self
pub fn on_cancel(self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_select( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
