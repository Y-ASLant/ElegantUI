# Breadcrumb · 面包屑

`elegant_ui::component::Breadcrumb`

## 使用与默认行为 · Usage and defaults

The final crumb denotes the current location. Ancestors request navigation by key.

点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。

[Gallery · breadcrumb](../../examples/gallery/general.rs#L23) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn child(self, item: impl Into<BreadcrumbItem>) -> Self
pub fn children( self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, item: BreadcrumbItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
