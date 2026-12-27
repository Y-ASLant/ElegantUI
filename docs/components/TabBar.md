# TabBar · 标签栏

`elegant_ui::component::TabBar`

## 使用与默认行为 · Usage and defaults

Keep a stable selected tab key even when dragging tabs into a different order.

切换或拖动标签调整顺序，当前选中项随同移动。

[Gallery · tab_bar](../../examples/gallery/integrations.rs#L393) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> TabBar
pub fn with_variant(self, variant: TabVariant) -> TabBar
pub fn pill(self) -> TabBar
pub fn outline(self) -> TabBar
pub fn segmented(self) -> TabBar
pub fn underline(self) -> TabBar
pub fn folder(self) -> TabBar
pub fn menu(self, menu: bool) -> TabBar
pub fn max_width(self, width: impl Into<Pixels>) -> TabBar
pub fn track_scroll(self, scroll_handle: &ScrollHandle) -> TabBar
pub fn prefix(self, prefix: impl IntoElement) -> TabBar
pub fn suffix(self, suffix: impl IntoElement) -> TabBar
pub fn children( self, children: impl IntoIterator<Item = impl Into<Tab>>, ) -> TabBar
pub fn child(self, child: impl Into<Tab>) -> TabBar
pub fn selected_index(self, index: usize) -> TabBar
pub fn last_empty_space(self, last_empty_space: impl IntoElement) -> TabBar
pub fn context_menu<F>(self, f: F) -> TabBarwhere F: Fn(usize, PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static,
```

## 事件 · Events

```text
pub fn on_click<F>(self, on_click: F) -> TabBarwhere F: Fn(&usize, &mut Window, &mut App) + 'static,
pub fn on_reorder<F>(self, on_reorder: F) -> TabBarwhere F: Fn(usize, usize, &mut Window, &mut App) + 'static,
```
