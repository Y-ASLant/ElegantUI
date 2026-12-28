# TextField · 输入框

`elegant_ui::component::TextField`

## 使用与默认行为 · Usage and defaults

Own an InputState per field. Read-only mode preserves selection and copying.

单行文本输入，支持清空、右键编辑和焦点强调线。

[Gallery · input](../../examples/gallery/samples.rs#L1821) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn configure_input(self, configure: impl FnOnce(Input) -> Input) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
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
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
