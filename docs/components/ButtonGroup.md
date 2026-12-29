# ButtonGroup · 按钮组

`elegant_ui::component::ButtonGroup`

## 使用与默认行为 · Usage and defaults

Use GroupButton children and the Selectable trait. Selection is exclusive by default. Enable multiple(true) for independent choices. OnChange reports a slice of selected indices.

切换左对齐、居中和右对齐。组内只保留一个选中项。

[Gallery · button_group](../../examples/gallery/families.rs#L110) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> ButtonGroup
pub fn child(self, child: Button) -> ButtonGroup
pub fn children(self, children: impl IntoIterator<Item = Button>) -> ButtonGroup
pub fn multiple(self, multiple: bool) -> ButtonGroup
pub fn layout(self, layout: Axis) -> ButtonGroup
pub fn compact(self) -> ButtonGroup
pub fn outline(self) -> ButtonGroup
```

## 事件 · Events

```text
pub fn on_click( self, handler: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static, ) -> ButtonGroup
```
