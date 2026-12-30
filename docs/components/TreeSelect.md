# TreeSelect · 树形选择器

`elegant_ui::component::TreeSelect`

## 使用与默认行为 · Usage and defaults

默认没有选中叶，分支初始展开。展开工作区，搜索并勾选分支或叶子。父级显示部分选中。

Branches start expanded. Multi-select reports leaf keys and skips disabled descendants.

Expand the hierarchy and choose a node.

[Gallery · tree_select](../../examples/gallery/suite.rs#L105) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    TreeSelect::new("selection")
        .item(
            ChoiceNode::new("project", "项目")
                .children([ChoiceNode::new("a", "文档"), ChoiceNode::new("b", "图标")]),
        )
        .selected(keys)
        .with_size(ControlSize::Medium)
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
    TreeSelect::new("selection")
        .item(ChoiceNode::new("project", "Project").children([
            ChoiceNode::new("a", "Documents"),
            ChoiceNode::new("b", "Icon"),
        ]))
        .selected(keys)
        .with_size(ControlSize::Medium)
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
