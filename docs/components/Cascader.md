# Cascader · 级联选择器

`elegant_ui::component::Cascader`

## 使用与默认行为 · Usage and defaults

路径为空，从第一级开始。选择设计后异步加载下一级。切换父项会清除后续路径。

An empty path starts at the first level. Selecting an ancestor truncates the path. Lazy nodes request children from the host.

Choose an item through a series of levels.

[Gallery · cascader](../../gallery/src/suite.rs#L125) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
