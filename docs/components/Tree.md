# Tree · 树形控件

`elegant_ui::component::Tree`

## 使用与默认行为 · Usage and defaults

节点、展开键与选择来自树状态。点击文件夹或使用左右键展开和收起，用上下键选择节点。

Keep tree state outside render. Selection and expansion have distinct callbacks.

Expand folders and select a document.

[Gallery · tree_view](../../examples/gallery/controls.rs#L438) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
