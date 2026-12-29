# List · 可搜索列表

`elegant_ui::component::List`

## 使用与默认行为 · Usage and defaults

Search is off by default in the helper. Disabled rows are skipped by keyboard navigation.

搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。

[Gallery · list_view](../../examples/gallery/controls.rs#L430) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn scrollbar_visible(self, visible: bool) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn state( items: impl IntoIterator<Item = ListItem>, w: &mut Window, cx: &mut Context<'_, ListState>, ) -> ListState
pub fn new(state: &Entity<ListState>) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
