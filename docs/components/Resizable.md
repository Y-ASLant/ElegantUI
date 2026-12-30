# Resizable · 可调面板

`elegant_ui::component::Resizable`

## 使用与默认行为 · Usage and defaults

各面板初始尺寸和约束来自宿主。拖动中间分隔线调整两侧宽度。点击还原重置左侧宽度。

Keep panel state and size constraints in the host. Persist sizes only when needed.

Drag the divider and check the minimum pane size.

[Gallery · resizable](../../examples/gallery/controls.rs#L389) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let panels = w.use_keyed_state("split", cx, |_, _| ResizableState::default());
    div().w_full().h(px(112.)).child(
        Resizable::new("workspace")
            .with_state(&panels)
            .child(resizable_panel().size(px(100.)).child("大纲"))
            .child(resizable_panel().child("正文")),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let panels = w.use_keyed_state("split", cx, |_, _| ResizableState::default());
    div().w_full().h(px(112.)).child(
        Resizable::new("workspace")
            .with_state(&panels)
            .child(resizable_panel().size(px(100.)).child("Outline"))
            .child(resizable_panel().child("Body")),
    )
}
```

</details>

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn vertical(self) -> Self
pub fn with_state(self, state: &Entity<ResizableState>) -> Self
pub fn child(self, panel: ResizablePanel) -> Self
pub fn panel(self, content: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_resize( self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static, ) -> Self
```
