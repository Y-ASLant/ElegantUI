# Sidebar · 可折叠侧栏

`elegant_ui::component::Sidebar`

## 使用与默认行为 · Usage and defaults

未指定选中项，默认宽 196 px。点击菜单按钮在图标和文字模式间切换。展开项目查看子项，方向键可移动焦点。

Use stable selection and expansion keys when changing the item hierarchy.

Navigate between sections and expand a group.

[Gallery · side_menu](../../gallery/src/controls.rs#L325) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("side", cx, |_, _| SharedString::from("home"));
    let key = state.read(cx).clone();
    div().h(px(160.)).child(
        Sidebar::new("nav")
            .selected(key)
            .item(SidebarItem::new("home", "首页"))
            .item(SidebarItem::new("settings", "设置"))
            .with_size(ControlSize::Medium)
            .on_change(move |key, w, cx| {
                state.update(cx, |s, _| *s = key.clone());
                w.refresh();
            }),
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
    let state = w.use_keyed_state("side", cx, |_, _| SharedString::from("home"));
    let key = state.read(cx).clone();
    div().h(px(160.)).child(
        Sidebar::new("nav")
            .selected(key)
            .item(SidebarItem::new("home", "Home"))
            .item(SidebarItem::new("settings", "Settings"))
            .with_size(ControlSize::Medium)
            .on_change(move |key, w, cx| {
                state.update(cx, |s, _| *s = key.clone());
                w.refresh();
            }),
    )
}
```

</details>

Traits · `Sizable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn side(self, side: Side) -> Self
pub fn collapsible(self, mode: impl Into<SidebarCollapsible>) -> Self
pub fn child(self, item: SidebarItem) -> Self
pub fn children(self, items: impl IntoIterator<Item = SidebarItem>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn width(self, width: Pixels) -> Self
pub fn items(self, items: impl IntoIterator<Item = SidebarItem>) -> Self
pub fn item(self, item: SidebarItem) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn collapsed(self, collapsed: bool) -> Self
pub fn header(self, child: impl IntoElement) -> Self
pub fn footer(self, child: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
