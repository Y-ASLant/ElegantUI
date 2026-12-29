# ToggleGroup · 切换按钮组

`elegant_ui::component::ToggleGroup`

## 使用与默认行为 · Usage and defaults

The host owns a bool per Toggle. OnChange reports all flags in child order. Use segmented() for joined edges or single() to allow at most one checked child.

分别切换粗体、斜体和下划线，可以同时启用多项。

[Gallery · toggle_group](../../examples/gallery/families.rs#L146) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn child(self, item: Toggle) -> Self
pub fn children(self, items: impl IntoIterator<Item = Toggle>) -> Self
pub fn segmented(self) -> Self
pub fn single(self) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static, ) -> Self
```
