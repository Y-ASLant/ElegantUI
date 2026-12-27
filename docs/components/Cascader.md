# Cascader · 级联选择器

`elegant_ui::component::Cascader`

## 使用与默认行为 · Usage and defaults

An empty path starts at the first level. Selecting an ancestor truncates the path. Lazy nodes request children from the host.

选择设计后异步加载下一级。切换父项会清除后续路径。

[Gallery · cascader](../../examples/gallery/suite.rs#L119) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, item: ChoiceNode) -> Self
pub fn items(self, nodes: impl IntoIterator<Item = ChoiceNode>) -> Self
pub fn selected( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_request( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
