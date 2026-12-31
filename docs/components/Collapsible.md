# Collapsible · 独立折叠区

`elegant_ui::component::Collapsible`

## 使用与默认行为 · Usage and defaults

初始收起。点击标题或按 Enter 展开与收起，快速反向操作时平滑过渡。

Initially closed. A single boolean controls expansion.

Show or hide optional information.

[Gallery · collapsible](../../gallery/src/integrations.rs#L74) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
