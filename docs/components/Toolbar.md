# Toolbar · 分组工具栏

`elegant_ui::component::Toolbar`

## 使用与默认行为 · Usage and defaults

Group related actions together and provide accessible names for icon-only buttons.

点击工具栏中的按钮切换编辑状态，工具组共享控件尺寸。

[Gallery · toolbar_group](../../examples/gallery/integrations.rs#L555) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Toolbar
pub fn disabled(self, disabled: bool) -> Toolbar
pub fn child(self, child: impl Sizable + IntoElement + 'static) -> Toolbar
pub fn children<T>(self, children: impl IntoIterator<Item = T>) -> Toolbarwhere T: Sizable + IntoElement + 'static,
pub fn content(self, content: impl IntoElement) -> Toolbar
pub fn contents(self, contents: impl IntoIterator<Item = AnyElement>) -> Toolbar
```
