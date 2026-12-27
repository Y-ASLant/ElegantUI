# PropertyGrid · 属性编辑器

`elegant_ui::component::PropertyGrid`

## 使用与默认行为 · Usage and defaults

Use group_with_id for dynamic groups. Group keys survive translation and reordering. Match edits by property key.

展开和折叠属性组，编辑标题显示与对齐选项。

[Gallery · property_grid](../../examples/gallery/suite.rs#L172) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn group( self, label: impl Into<SharedString>, rows: impl IntoIterator<Item = Property>, ) -> Self
pub fn group_with_id( self, key: impl Into<SharedString>, label: impl Into<SharedString>, rows: impl IntoIterator<Item = Property>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&Property, &mut Window, &mut App) + 'static, ) -> Self
```
