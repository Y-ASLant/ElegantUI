# PropertyGrid · 属性编辑器

`elegant_ui::component::PropertyGrid`

## 使用与默认行为 · Usage and defaults

初始值随属性项，分组控制折叠状态。展开和折叠属性组，编辑标题显示与对齐选项。

Use group_with_id for dynamic groups. Group keys survive translation and reordering. Match edits by property key.

Edit named properties in a group.

[Gallery · property_grid](../../examples/gallery/suite.rs#L178) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
