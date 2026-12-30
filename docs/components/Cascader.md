# Cascader · 级联选择器

`elegant_ui::component::Cascader`

## 使用与默认行为 · Usage and defaults

路径为空，从第一级开始。选择设计后异步加载下一级。切换父项会清除后续路径。

An empty path starts at the first level. Selecting an ancestor truncates the path. Lazy nodes request children from the host.

Choose an item through a series of levels.

[Gallery · cascader](../../examples/gallery/suite.rs#L125) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    Cascader::new("selection")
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
    Cascader::new("selection")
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
pub fn item(self, item: ChoiceNode) -> Self
pub fn items(self, nodes: impl IntoIterator<Item = ChoiceNode>) -> Self
pub fn selected( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_request( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
