# MaskedInput · 掩码输入框

`elegant_ui::component::MaskedInput`

## 使用与默认行为 · Usage and defaults

从状态读取掩码，未输入时显示格式提示。输入两位字母与四位数字，分隔符自动补全。

Pass the input pattern to state once. Kit handles separators, selection and undo.

Enter a code that follows the displayed format.

[Gallery · masked_input](../../examples/gallery/suite.rs#L235) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("mask", cx, |w, cx| MaskedInput::state("AA-9999", w, cx));
    MaskedInput::new(&state)
        .label("编号")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("mask", cx, |w, cx| MaskedInput::state("AA-9999", w, cx));
    MaskedInput::new(&state)
        .label("ID")
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn state( mask: &str, w: &mut Window, cx: &mut Context<'_, InputState>, ) -> InputState
pub fn new(state: &Entity<InputState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
