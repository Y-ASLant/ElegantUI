# Dock · 停靠面板

`elegant_ui::component::Dock`

## 使用与默认行为 · Usage and defaults

从持久化实体恢复布局，窗格内容由宿主提供。打开工作区，拖动页签到边缘拆分面板，或移入另一个标签组。点击还原可重置布局。

Create the dock state once. Layout serialization and restoring panel types are host responsibilities.

Open the workspace, rearrange tabs and restore the layout.

[Gallery · dock](../../examples/gallery/advanced.rs#L130) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
