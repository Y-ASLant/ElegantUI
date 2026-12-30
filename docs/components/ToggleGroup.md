# ToggleGroup · 切换按钮组

`elegant_ui::component::ToggleGroup`

## 使用与默认行为 · Usage and defaults

初值由各子项提供，单选和分段布局需要显式启用。分别切换粗体、斜体和下划线，可以同时启用多项。

The host owns a bool per Toggle. OnChange reports all flags in child order. Use segmented() for joined edges or single() to allow at most one checked child.

Choose any combination of text styles.

[Gallery · toggle_group](../../examples/gallery/families.rs#L165) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("styles", cx, |_, _| vec![true, false, false]);
    let checks = state.read(cx).clone();
    ToggleGroup::new("format")
        .accessibility_label("格式")
        .outline()
        .segmented()
        .children(
            ["粗体", "斜体", "下划线"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| Toggle::new(i).label(name).checked(checks[i])),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("styles", cx, |_, _| vec![true, false, false]);
    let checks = state.read(cx).clone();
    ToggleGroup::new("format")
        .accessibility_label("Format")
        .outline()
        .segmented()
        .children(
            ["Bold", "Italic", "Underline"]
                .into_iter()
                .enumerate()
                .map(|(i, name)| Toggle::new(i).label(name).checked(checks[i])),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn child(self, item: Toggle) -> Self
pub fn children(self, items: impl IntoIterator<Item = Toggle>) -> Self
pub fn segmented(self) -> Self
pub fn single(self) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[bool], &mut Window, &mut App) + 'static, ) -> Self
```
