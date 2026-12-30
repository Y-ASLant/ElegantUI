# NativeMenu · 原生菜单

`elegant_ui::component::NativeMenu`

## 使用与默认行为 · Usage and defaults

由操作系统绘制，应用提供菜单项与动作。打开预览后点击系统菜单，用操作项切换排序方式。由当前平台绘制菜单。

Bind GPUI actions to platform menu commands. Appearance depends on the host OS.

Open a platform menu to change the sample sort order.

[Gallery · native_menu](../../examples/gallery/communication.rs#L329) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Button::new("sort").label("排序").on_click(|event, w, cx| {
        NativeMenu::new()
            .menu("全选", Box::new(kit::component::input::SelectAll))
            .show(event.position(), w, cx);
    })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Button::new("sort").label("Sort").on_click(|event, w, cx| {
        NativeMenu::new()
            .menu("Select all", Box::new(kit::component::input::SelectAll))
            .show(event.position(), w, cx);
    })
}
```

</details>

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
