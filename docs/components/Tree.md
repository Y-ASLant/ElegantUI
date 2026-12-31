# Tree · 树形控件

`elegant_ui::component::Tree`

## 使用与默认行为 · Usage and defaults

节点、展开键与选择来自树状态。点击文件夹或使用左右键展开和收起，用上下键选择节点。

Keep tree state outside render. Selection and expansion have distinct callbacks.

Expand folders and select a document.

[Gallery · tree_view](../../gallery/src/controls.rs#L438) · [API](../../API.md) · [Index](README.md)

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
    let tree = w.use_keyed_state("folders", cx, |_, cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("docs", "文档")
                .expanded(true)
                .child(TreeItem::new("notes", "笔记")),
        ])
    });
    div()
        .w_full()
        .h(px(110.))
        .child(Tree::new(&tree).with_size(ControlSize::Medium))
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
    let tree = w.use_keyed_state("folders", cx, |_, cx| {
        TreeState::new(cx).items(vec![
            TreeItem::new("docs", "Documents")
                .expanded(true)
                .child(TreeItem::new("notes", "Notes")),
        ])
    });
    div()
        .w_full()
        .h(px(110.))
        .child(Tree::new(&tree).with_size(ControlSize::Medium))
}
```

</details>

Traits · `Sizable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn context_menu( self, build: impl Fn(usize, &TreeEntry, PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static, ) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn new(state: &Entity<TreeState>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_toggle( self, f: impl Fn(&TreeEvent, &mut Window, &mut App) + 'static, ) -> Self
```
