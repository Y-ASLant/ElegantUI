# Sidebar · 可折叠侧栏

`elegant_ui::component::Sidebar`

## 使用与默认行为 · Usage and defaults

Use stable selection and expansion keys when changing the item hierarchy.

点击菜单按钮在图标和文字模式间切换。展开项目查看子项，方向键可移动焦点。

[Gallery · side_menu](../../examples/gallery/controls.rs#L301) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn side(self, side: Side) -> Self
pub fn collapsible(self, mode: impl Into<SidebarCollapsible>) -> Self
pub fn child(self, item: SidebarItem) -> Self
pub fn children(self, items: impl IntoIterator<Item = SidebarItem>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(self, width: Pixels) -> Self
pub fn items(self, items: impl IntoIterator<Item = SidebarItem>) -> Self
pub fn item(self, item: SidebarItem) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn collapsed(self, collapsed: bool) -> Self
pub fn header(self, child: impl IntoElement) -> Self
pub fn footer(self, child: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
