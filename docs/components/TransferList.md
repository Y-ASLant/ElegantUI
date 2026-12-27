# TransferList · 穿梭框

`elegant_ui::component::TransferList`

## 使用与默认行为 · Usage and defaults

The selected collection contains the destination keys. Checkmarks are temporary until a transfer is requested.

勾选列，使用箭头批量移动。顶部复选框可全选当前列表。

[Gallery · transfer_list](../../examples/gallery/suite.rs#L153) · [API](../../API.md) · [Index](README.md)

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
