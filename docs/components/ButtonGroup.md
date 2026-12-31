# ButtonGroup · 按钮组

`elegant_ui::component::ButtonGroup`

## 使用与默认行为 · Usage and defaults

子项提供选中值，默认单选，组内按钮可单独设置尺寸。切换左对齐、居中和右对齐。组内只保留一个选中项。

Use GroupButton children and the Selectable trait. Selection is exclusive by default. Enable multiple(true) for independent choices. OnChange reports a slice of selected indices.

Choose a text alignment.

[Gallery · button_group](../../gallery/src/families.rs#L112) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
