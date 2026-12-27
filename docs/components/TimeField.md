# TimeField · 时间输入

`elegant_ui::component::TimeField`

## 使用与默认行为 · Usage and defaults

Kit owns the active time segment. Changes are user edits. Programmatic updates are silent.

点击时、分或秒后输入数字，左右键切换分段，上下键调整时间。可切换 12 和 24 小时制。

[Gallery · time_field](../../examples/gallery/controls.rs#L194) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<TimeFieldState>) -> Self
pub fn invalid(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&TimeFieldEvent, &mut Window, &mut App) + 'static, ) -> Self
```
