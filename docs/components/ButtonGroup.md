# ButtonGroup · 按钮组

`elegant_ui::component::ButtonGroup`

## 使用与默认行为 · Usage and defaults

子项提供选中值，默认单选，组内按钮可单独设置尺寸。切换左对齐、居中和右对齐。组内只保留一个选中项。

Use GroupButton children and the Selectable trait. Selection is exclusive by default. Enable multiple(true) for independent choices. OnChange reports a slice of selected indices.

Choose a text alignment.

[Gallery · button_group](../../examples/gallery/families.rs#L112) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("align", cx, |_, _| vec![0usize]);
    let selected = state.read(cx).clone();
    ButtonGroup::new("align-buttons")
        .outline()
        .children(
            ["左对齐", "居中", "右对齐"]
                .into_iter()
                .enumerate()
                .map(|(i, text)| {
                    GroupButton::new(i)
                        .label(text)
                        .selected(selected.contains(&i))
                        .aria_selected(selected.contains(&i))
                }),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("align", cx, |_, _| vec![0usize]);
    let selected = state.read(cx).clone();
    ButtonGroup::new("align-buttons")
        .outline()
        .children(
            ["Align left", "Center", "Align right"]
                .into_iter()
                .enumerate()
                .map(|(i, text)| {
                    GroupButton::new(i)
                        .label(text)
                        .selected(selected.contains(&i))
                        .aria_selected(selected.contains(&i))
                }),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> ButtonGroup
pub fn child(self, child: Button) -> ButtonGroup
pub fn children(self, children: impl IntoIterator<Item = Button>) -> ButtonGroup
pub fn multiple(self, multiple: bool) -> ButtonGroup
pub fn layout(self, layout: Axis) -> ButtonGroup
pub fn compact(self) -> ButtonGroup
pub fn outline(self) -> ButtonGroup
```

## 事件 · Events

```text
pub fn on_click( self, handler: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static, ) -> ButtonGroup
```
