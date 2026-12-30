# List · 可搜索列表

`elegant_ui::component::List`

## 使用与默认行为 · Usage and defaults

选择与搜索由列表状态维护，空结果可定制。搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。

Search is off by default in the helper. Disabled rows are skipped by keyboard navigation.

Search by project or type and select a row.

[Gallery · list_view](../../examples/gallery/controls.rs#L448) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("documents", cx, |w, cx| {
        List::state(
            [
                ListItem::new("doc", "季度报告"),
                ListItem::new("design", "组件画廊"),
            ],
            w,
            cx,
        )
    });
    div().w_full().h(px(144.)).child(
        List::new(&state)
            .search_placeholder("搜索文档")
            .with_size(ControlSize::Medium),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("documents", cx, |w, cx| {
        List::state(
            [
                ListItem::new("doc", "Quarterly report"),
                ListItem::new("design", "Gallery"),
            ],
            w,
            cx,
        )
    });
    div().w_full().h(px(144.)).child(
        List::new(&state)
            .search_placeholder("Search documents")
            .with_size(ControlSize::Medium),
    )
}
```

</details>

Traits · `Sizable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn scrollbar_visible(self, visible: bool) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn state( items: impl IntoIterator<Item = ListItem>, w: &mut Window, cx: &mut Context<'_, ListState>, ) -> ListState
pub fn new(state: &Entity<ListState>) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
