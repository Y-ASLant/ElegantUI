# TransferList · 穿梭框

`elegant_ui::component::TransferList`

## 使用与默认行为 · Usage and defaults

目标键集合初始为空，勾选和移动是两个动作。勾选列，使用箭头批量移动。顶部复选框可全选当前列表。

The selected collection contains the destination keys. Checkmarks are temporary until a transfer is requested.

Move selected items between two lists.

[Gallery · transfer_list](../../examples/gallery/suite.rs#L159) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    TransferList::new("selection")
        .items([ChoiceNode::new("a", "文档"), ChoiceNode::new("b", "图标")])
        .selected(keys)
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    TransferList::new("selection")
        .items([
            ChoiceNode::new("a", "Documents"),
            ChoiceNode::new("b", "Icon"),
        ])
        .selected(keys)
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

</details>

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
