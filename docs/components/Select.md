# Select · 下拉选择

`elegant_ui::component::Select`

## 使用与默认行为 · Usage and defaults

The host commits stable keys. Set search_placeholder to filter by key or label. Empty lists are disabled unless an empty builder is supplied. The clear button needs on_clear. Use variable_item_height(true) for multiline options. The default virtual list uses one uniform row height.

打开列表，用方向键移动、Enter 确认或 Esc 取消。

[Gallery · select](../../examples/gallery/samples.rs#L1897) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn cleanable(self, enabled: bool) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
pub fn highlight_matches(self, enabled: bool) -> Self
pub fn variable_item_height(self, variable: bool) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn empty<E: IntoElement + 'static>( self, build: impl Fn(&mut Window, &App) -> E + 'static, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item( self, key: impl Into<SharedString>, label: impl Into<SharedString>, ) -> Self
pub fn item_disabled( self, key: impl Into<SharedString>, label: impl Into<SharedString>, disabled: bool, ) -> Self
pub fn items( self, items: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn placeholder(self, label: impl Into<SharedString>) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn compact(self, compact: bool) -> Self
pub fn menu_width(self, width: Pixels) -> Self
pub fn menu_max_h(self, max_height: Pixels) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn title_prefix(self, prefix: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_clear( self, callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_open_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
