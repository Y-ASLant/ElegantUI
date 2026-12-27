# NativeMenu · 原生菜单

`elegant_ui::component::NativeMenu`

## 使用与默认行为 · Usage and defaults

Bind GPUI actions to platform menu commands. Appearance depends on the host OS.

打开预览后点击系统菜单，用操作项切换排序方式。由当前平台绘制菜单。

[Gallery · native_menu](../../examples/gallery/communication.rs#L323) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> NativeMenu
pub fn menu( self, label: impl Into<SharedString>, action: Box<dyn Action>, ) -> NativeMenu
pub fn menu_with_disabled( self, label: impl Into<SharedString>, disabled: bool, action: Box<dyn Action>, ) -> NativeMenu
pub fn menu_with_check( self, label: impl Into<SharedString>, checked: bool, action: Box<dyn Action>, ) -> NativeMenu
pub fn menu_with_icon( self, label: impl Into<SharedString>, icon: impl Into<Icon>, action: Box<dyn Action>, ) -> NativeMenu
pub fn menu_with_icon_disabled( self, label: impl Into<SharedString>, icon: impl Into<Icon>, disabled: bool, action: Box<dyn Action>, ) -> NativeMenu
pub fn menu_with_icon_and_disabled( self, label: impl Into<SharedString>, icon: impl Into<Icon>, action: Box<dyn Action>, disabled: bool, ) -> NativeMenu
pub fn separator(self) -> NativeMenu
pub fn submenu( self, label: impl Into<SharedString>, submenu: NativeMenu, ) -> NativeMenu
pub fn is_empty(&self) -> bool
pub fn show(self, position: Point<Pixels>, window: &mut Window, cx: &mut App)
```
