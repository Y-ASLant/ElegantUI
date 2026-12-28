# Avatar · 头像

`elegant_ui::component::Avatar`

## 使用与默认行为 · Usage and defaults

The name supplies fallback initials. Provide an optional image, status and activation handler.

点击头像切换用户，查看姓名缩写、默认头像和在线状态。

[Gallery · avatar](../../examples/gallery/controls.rs#L112) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn placeholder(self, icon: impl Into<Icon>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn name(self, name: impl Into<SharedString>) -> Self
pub fn src(self, source: impl Into<ImageSource>) -> Self
pub fn status(self, status: Status) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
