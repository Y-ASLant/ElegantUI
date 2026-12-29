# OtpInput · 验证码输入

`elegant_ui::component::OtpInput`

## 使用与默认行为 · Usage and defaults

Create OtpState with a fixed digit count. Keyboard entry emits on_change then on_complete at capacity. Programmatic updates are silent. Masking only affects display.

输入六位示例数字，填满后显示提示。退格可修改，示例不会发送数据。

[Gallery · otp_input](../../examples/gallery/families.rs#L207) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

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
