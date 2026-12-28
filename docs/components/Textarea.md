# Textarea · 多行输入框

`elegant_ui::component::Textarea`

## 使用与默认行为 · Usage and defaults

Own a TextareaState. Choose a fixed number of rows or auto growth when constructing the state.

输入多行备注，按 Enter 换行，查看实时字符数。

[Gallery · textarea](../../examples/gallery/essentials.rs#L159) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn configure_input( self, configure: impl FnOnce(Textarea) -> Textarea, ) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
pub fn new(state: &Entity<TextareaState>) -> Self
pub fn label(self, name: impl Into<SharedString>) -> Self
pub fn placeholder(self, value: impl Into<SharedString>) -> Self
pub fn readonly(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
