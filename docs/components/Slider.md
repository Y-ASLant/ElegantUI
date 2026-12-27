# Slider · 滑块

`elegant_ui::component::Slider`

## 使用与默认行为 · Usage and defaults

Keep SliderState in the host. Set the range and step on the state. Use on_change for live updates and on_release to commit a value or interval.

拖动滑块或按方向键调整音量，右侧同步显示百分比。

[Gallery · slider](../../examples/gallery/essentials.rs#L124) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<SliderState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_release( self, callback: impl Fn(&SliderValue, &mut Window, &mut App) + 'static, ) -> Self
```
