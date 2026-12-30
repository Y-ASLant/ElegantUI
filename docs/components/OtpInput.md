# OtpInput · 验证码输入

`elegant_ui::component::OtpInput`

## 使用与默认行为 · Usage and defaults

位数和掩码由 OtpState 提供，未输入时保留空格轮廓。输入六位示例数字，填满后显示提示。退格可修改，示例不会发送数据。

Create OtpState with a fixed digit count. Keyboard entry emits on_change then on_complete at capacity. Programmatic updates are silent. Masking only affects display.

Enter digits into grouped fields.

[Gallery · otp_input](../../examples/gallery/families.rs#L226) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("otp", cx, |w, cx| OtpState::new(6, w, cx));
    OtpInput::new(&state)
        .groups(2)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_complete(|_, w, cx| {
            Toast::new("已填满六位数字").show(w, cx);
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("otp", cx, |w, cx| OtpState::new(6, w, cx));
    OtpInput::new(&state)
        .groups(2)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_complete(|_, w, cx| {
            Toast::new("All six digits entered").show(w, cx);
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<OtpState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn groups(self, groups: usize) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_complete( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
