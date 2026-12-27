# Combobox · 可搜索选择框

`elegant_ui::component::Combobox`

## 使用与默认行为 · Usage and defaults

Search is enabled by the state helper. Subscribe to committed keys separately from free text.

按名称或英文标识搜索城市。用方向键选择，回车确认，Esc 关闭。

[Gallery · combobox](../../examples/gallery/essentials.rs#L147) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn state( items: impl IntoIterator<Item = ComboItem>, w: &mut Window, cx: &mut Context<'_, ComboboxState>, ) -> ComboboxState
pub fn new(state: &Entity<ComboboxState>) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
pub fn empty_text(self, text: impl Into<SharedString>) -> Self
pub fn menu_max_h(self, height: Pixels) -> Self
```

## 事件 · Events

```text
pub fn on_open_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
