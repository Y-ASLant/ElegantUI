# TimeField · 时间输入

`elegant_ui::component::TimeField`

## 使用与默认行为 · Usage and defaults

新建实体默认到分钟，程序赋值不发送用户变更。点击时、分或秒后输入数字，左右键切换分段，上下键调整时间。可切换 12 和 24 小时制。

Kit owns the active time segment. Changes are user edits. Programmatic updates are silent.

Select a time segment and adjust it using the keyboard.

[Gallery · time_field](../../examples/gallery/controls.rs#L214) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
