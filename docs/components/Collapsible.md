# Collapsible · 独立折叠区

`elegant_ui::component::Collapsible`

## 使用与默认行为 · Usage and defaults

初始收起。点击标题或按 Enter 展开与收起，快速反向操作时平滑过渡。

Initially closed. A single boolean controls expansion.

Show or hide optional information.

[Gallery · collapsible](../../examples/gallery/integrations.rs#L74) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("visibility", cx, |_, _| false);
    let open = *state.read(cx);
    Collapsible::new("details")
        .label("更多信息")
        .content("文档大小 12 KB")
        .open(open)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("visibility", cx, |_, _| false);
    let open = *state.read(cx);
    Collapsible::new("details")
        .label("More information")
        .content("File size 12 KB")
        .open(open)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn motion_id(self, id: impl Into<ElementId>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn open(self, open: bool) -> Self
pub fn content(self, body: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
