# TextField · 输入框

`elegant_ui::component::TextField`

## 使用与默认行为 · Usage and defaults

Own an InputState per field. Prefix, suffix and tokens are separate from typed text. Use appearance, bordered and focus_bordered to control the frame.

单行文本输入，支持清空、右键编辑和焦点强调线。

[Gallery · input](../../examples/gallery/samples.rs#L1821) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn token<E: IntoElement>( self, draw: impl Fn(&InlineTokenContext, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn configure_input(self, configure: impl FnOnce(Input) -> Input) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn aria_label(self, label: impl Into<SharedString>) -> Self
pub fn role(self, role: impl Into<RoleOverride>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn list<D: ListDelegate>(self, list: &Entity<ListState<D>>) -> Self
pub fn cleanable(self, enabled: bool) -> Self
pub fn h(self, height: impl Into<DefiniteLength>) -> Self
pub fn h_full(self) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn bordered(self, enabled: bool) -> Self
pub fn focus_bordered(self, enabled: bool) -> Self
pub fn new(state: &Entity<InputState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn readonly(self, value: bool) -> Self
pub fn clearable(self, value: bool) -> Self
pub fn prefix(self, content: impl IntoElement) -> Self
pub fn suffix(self, content: impl IntoElement) -> Self
pub fn invalid(self, invalid: bool) -> Self
pub fn content_type(self, kind: InputContentType) -> Self
pub fn mask_toggle(self) -> Self
```

## 事件 · Events

```text
pub fn on_token_click( self, f: impl Fn(&InlineTokenClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_token_hover( self, f: impl Fn(&InlineTokenHoverEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
