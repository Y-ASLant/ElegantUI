# Segments · 分段控件

`elegant_ui::component::Segments`

## 使用与默认行为 · Usage and defaults

未选或键失效时回退到首项，空集合不绘制滑块。在互斥选项之间切换，选中标记会跟随目标位置和宽度移动。

Use stable keys. Give every icon-only Segment a localized accessibility_label. Arrow keys follow the layout direction.

Choose one period and move the selection with the arrow keys.

[Gallery · segments](../../examples/gallery/samples.rs#L1812) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("period", cx, |_, _| SharedString::from("week"));
    let selected = state.read(cx).clone();
    Segments::new("scope")
        .items([
            Segment::new("day", "日"),
            Segment::new("week", "周"),
            Segment::new("month", "月"),
        ])
        .selected(selected)
        .with_size(ControlSize::Medium)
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
    let state = w.use_keyed_state("period", cx, |_, _| SharedString::from("week"));
    let selected = state.read(cx).clone();
    Segments::new("scope")
        .items([
            Segment::new("day", "Day"),
            Segment::new("week", "Week"),
            Segment::new("month", "Month"),
        ])
        .selected(selected)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn items(self, items: impl IntoIterator<Item = Segment>) -> Self
pub fn item(self, item: Segment) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn full_width(self, full_width: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
