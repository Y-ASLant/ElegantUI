# TimeField · 时间输入

`elegant_ui::component::TimeField`

## 使用与默认行为 · Usage and defaults

新建实体默认到分钟，程序赋值不发送用户变更。点击时、分或秒后输入数字，左右键切换分段，上下键调整时间。可切换 12 和 24 小时制。

Kit owns the active time segment. Changes are user edits. Programmatic updates are silent.

Select a time segment and adjust it using the keyboard.

[Gallery · time_field](../../gallery/src/controls.rs#L214) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("clock", cx, TimeFieldState::new);
    TimeField::new(&state)
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<TimeFieldState>) -> Self
pub fn invalid(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&TimeFieldEvent, &mut Window, &mut App) + 'static, ) -> Self
```
