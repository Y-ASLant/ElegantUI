# GridLayout · 自由网格

`elegant_ui::component::GridLayout`

## 使用与默认行为 · Usage and defaults

The host applies changes to pane positions and dimensions. Respect minimum dimensions.

拖动卡片重新排列，拖右下角调整尺寸，或使用键盘移动。点击还原重置布局。

[Gallery · grid_layout](../../examples/gallery/advanced.rs#L382) · [API](../../API.md) · [Index](README.md)

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>, state: &Entity<GridLayoutState>) -> Self
pub fn row_height(self, px_height: Pixels) -> Self
pub fn gap(self, gap: Pixels) -> Self
pub fn item(self, item: GridItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = GridItem>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&GridLayoutEvent, &mut Window, &mut App) + 'static, ) -> Self
```
