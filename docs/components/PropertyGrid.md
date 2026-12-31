# PropertyGrid · 属性编辑器

`elegant_ui::component::PropertyGrid`

## 使用与默认行为 · Usage and defaults

初始值随属性项，分组控制折叠状态。展开和折叠属性组，编辑标题显示与对齐选项。

Use group_with_id for dynamic groups. Group keys survive translation and reordering. Match edits by property key.

Edit named properties in a group.

[Gallery · property_grid](../../gallery/src/suite.rs#L178) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("properties", cx, |_, _| {
        Property::new("title", "显示标题", PropertyValue::Toggle(true))
    });
    let field = state.read(cx).clone();
    PropertyGrid::new("props")
        .group("卡片属性", [field])
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.clone());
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
    let state = w.use_keyed_state("properties", cx, |_, _| {
        Property::new("title", "Show title", PropertyValue::Toggle(true))
    });
    let field = state.read(cx).clone();
    PropertyGrid::new("props")
        .group("Card properties", [field])
        .with_size(ControlSize::Small)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn group( self, label: impl Into<SharedString>, rows: impl IntoIterator<Item = Property>, ) -> Self
pub fn group_with_id( self, key: impl Into<SharedString>, label: impl Into<SharedString>, rows: impl IntoIterator<Item = Property>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&Property, &mut Window, &mut App) + 'static, ) -> Self
```
