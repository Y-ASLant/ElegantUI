# ListItem · 可搜索列表

`elegant_ui::component::ListItem`

## 使用与默认行为 · Usage and defaults

Use stable keys. A suffix builder runs when the row renders. Use cx.listener or a Send and Sync callback for row actions.

搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。

[Gallery · list_view](../../examples/gallery/controls.rs#L430) · [API](../../API.md) · [Index](README.md)

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn selected(self, value: bool) -> Self
pub fn confirmed(self, value: bool) -> Self
pub fn separator(self) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn check_icon(self, icon: impl Into<Icon>) -> Self
pub fn suffix<E: IntoElement>( self, build: impl Fn(&mut Window, &mut App) -> E + Send + Sync + 'static, ) -> Self
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn detail(self, text: impl Into<SharedString>) -> Self
pub fn disabled(self, value: bool) -> Self
pub fn key(&self) -> &SharedString
pub fn label(&self) -> &SharedString
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_mouse_down( self, button: MouseButton, f: impl Fn(&MouseDownEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_mouse_enter( self, f: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
