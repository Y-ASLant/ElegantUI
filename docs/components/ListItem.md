# ListItem · 可搜索列表

`elegant_ui::component::ListItem`

## 使用与默认行为 · Usage and defaults

未选中，文字和辅助内容按行排列。搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。

Use stable keys. A suffix builder runs when the row renders. Use cx.listener or a Send and Sync callback for row actions.

Search by project or type and select a row.

[Gallery · list_view](../../gallery/src/controls.rs#L448) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

Traits · `Disableable` · `Selectable`

## 构造与属性 · Construction and properties

```text
pub fn selected(self, value: bool) -> Self
pub fn confirmed(self, value: bool) -> Self
pub fn separator(self) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn check_icon(self, icon: impl Into<Icon>) -> Self
pub fn suffix<E: IntoElement>( self, build: impl Fn(&mut Window, &mut App) -> E + Send + Sync + 'static, ) -> Self
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn detail(self, text: impl Into<SharedString>) -> Self
pub fn disabled(self, value: bool) -> Self
pub fn key(&self) -> &SharedString
pub fn label(&self) -> &SharedString
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_mouse_down( self, button: MouseButton, f: impl Fn(&MouseDownEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_mouse_enter( self, f: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
