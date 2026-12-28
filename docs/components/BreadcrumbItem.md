# BreadcrumbItem · 面包屑

`elegant_ui::component::BreadcrumbItem`

## 使用与默认行为 · Usage and defaults

An enabled ancestor can own its on_click action. In that case the group does not dispatch a second navigation request.

点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。

[Gallery · breadcrumb](../../examples/gallery/general.rs#L23) · [API](../../API.md) · [Index](README.md)

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
