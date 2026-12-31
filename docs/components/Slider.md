# Slider · 滑块

`elegant_ui::component::Slider`

## 使用与默认行为 · Usage and defaults

范围、步进和当前值来自 SliderState。拖动滑块或按方向键调整音量，右侧同步显示百分比。

Keep SliderState in the host. Set bounds and step on the state. A vertical slider needs a parent height. Reverse only changes the fill of a single-value slider. Use on_release for the final value.

Drag the thumb or use the keyboard to change volume.

[Gallery · slider](../../gallery/src/essentials.rs#L137) · [API](../../API.md) · [Index](README.md)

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
    let volume = w.use_keyed_state("volume", cx, |_, _| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    div().w_full().child(
        Slider::new(&volume)
            .label("音量")
            .with_size(ControlSize::Medium)
            .disabled(false)
            .on_release(|v, _, _| println!("{}", format!("音量 {v}"))),
    )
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
    let volume = w.use_keyed_state("volume", cx, |_, _| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    div().w_full().child(
        Slider::new(&volume)
            .label("Volume")
            .with_size(ControlSize::Medium)
            .disabled(false)
            .on_release(|v, _, _| println!("{}", format!("Volume {v}"))),
    )
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn new(state: &Entity<SliderState>) -> Self
pub fn horizontal(self) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn vertical(self) -> Self
pub fn reverse(self) -> Self
pub fn tab_stop(self, enabled: bool) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_release( self, callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static, ) -> Self
```
