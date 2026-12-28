# Slider · 滑块

`elegant_ui::component::Slider`

## 使用与默认行为 · Usage and defaults

Keep SliderState in the host. Set bounds and step on the state. A vertical slider needs a parent height. Reverse only changes the fill of a single-value slider. Use on_release for the final value.

拖动滑块或按方向键调整音量，右侧同步显示百分比。

[Gallery · slider](../../examples/gallery/essentials.rs#L124) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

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
