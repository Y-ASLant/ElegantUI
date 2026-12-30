# Toggle · 切换按钮

`elegant_ui::component::Toggle`

## 使用与默认行为 · Usage and defaults

未按下，宿主写回 checked。点击置顶，再次点击取消。也可用空格键切换。

A controlled pressed button. Pass checked and store the next bool from OnChange. Keep the label stable as the state changes.

Pin or unpin an item.

[Gallery · toggle_button](../../examples/gallery/families.rs#L150) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("pinned", cx, |_, _| false);
    let checked = *state.read(cx);
    Toggle::new("pin")
        .label("置顶")
        .outline()
        .checked(checked)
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
    let state = w.use_keyed_state("pinned", cx, |_, _| false);
    let checked = *state.read(cx);
    Toggle::new("pin")
        .label("Pin")
        .outline()
        .checked(checked)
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
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, name: &str) -> Self
pub fn tooltip(self, text: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn checked(self, checked: bool) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
