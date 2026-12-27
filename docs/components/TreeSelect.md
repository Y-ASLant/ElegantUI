# TreeSelect · 树形选择器

`elegant_ui::component::TreeSelect`

## 使用与默认行为 · Usage and defaults

Branches start expanded. Multi-select reports leaf keys and skips disabled descendants.

展开工作区，搜索并勾选分支或叶子。父级显示部分选中。

[Gallery · tree_select](../../examples/gallery/suite.rs#L99) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, node: ChoiceNode) -> Self
pub fn items(self, nodes: impl IntoIterator<Item = ChoiceNode>) -> Self
pub fn selected( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn placeholder(self, hint: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
