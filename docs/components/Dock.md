# Dock · 停靠面板

`elegant_ui::component::Dock`

## 使用与默认行为 · Usage and defaults

从持久化实体恢复布局，窗格内容由宿主提供。打开工作区，拖动页签到边缘拆分面板，或移入另一个标签组。点击还原可重置布局。

Create the dock state once. Layout serialization and restoring panel types are host responsibilities.

Open the workspace, rearrange tabs and restore the layout.

[Gallery · dock](../../gallery/src/advanced.rs#L130) · [API](../../API.md) · [Index](README.md)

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
    let state = w
        .use_keyed_state("dock", cx, |w, cx| {
            let tabs = ["大纲", "正文"].map(|name| {
                cx.new(|cx| DockPane::new(name, name, cx, move |_, _| div().child(name)))
            });
            let layout = DockLayout::h_split().child(Dock::tabs(tabs, cx), None);
            Dock::state("workspace", layout, w, cx)
        })
        .read(cx)
        .clone();
    div().w_full().h(px(200.)).child(Dock::new(&state))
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
    let state = w
        .use_keyed_state("dock", cx, |w, cx| {
            let tabs = ["Outline", "Body"].map(|name| {
                cx.new(|cx| DockPane::new(name, name, cx, move |_, _| div().child(name)))
            });
            let layout = DockLayout::h_split().child(Dock::tabs(tabs, cx), None);
            Dock::state("workspace", layout, w, cx)
        })
        .read(cx)
        .clone();
    div().w_full().h(px(200.)).child(Dock::new(&state))
}
```

</details>

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn tabs( panes: impl IntoIterator<Item = Entity<DockPane>>, cx: &App, ) -> DockLayout
pub fn state( id: impl Into<SharedString>, layout: DockLayout, w: &mut Window, cx: &mut App, ) -> Entity<DockState>
pub fn new(state: &Entity<DockState>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&DockEvent, &mut Window, &mut App) + 'static, ) -> Self
```
