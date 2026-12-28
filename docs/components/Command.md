# Command · 命令面板

`elegant_ui::component::Command`

## 使用与默认行为 · Usage and defaults

Use header, footer and empty for custom slots. on_change reports the highlighted key. Only on_confirm executes a command.

按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。

[Gallery · command](../../examples/gallery/advanced.rs#L290) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn searchable(self, enabled: bool) -> Self
pub fn filterable(self, enabled: bool) -> Self
pub fn highlight_matches(self, enabled: bool) -> Self
pub fn aria_label(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn max_h(self, height: impl Into<DefiniteLength>) -> Self
pub fn separator(self) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn bordered(self, enabled: bool) -> Self
pub fn header<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn footer<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn empty<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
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
