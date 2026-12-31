# Dialog · 窗口对话框

`elegant_ui::component::Dialog`

## 使用与默认行为 · Usage and defaults

调用 show 或触发器打开，基础面板默认宽 456 px。在普通 GPUI 视图的窗口层确认，关闭后显示通知。

Basic panels use the Fluent host. Modal options such as on_ok and on_cancel select the Kit dialog stack. Return false to keep the dialog open. Provide footer buttons explicitly.

Confirm or cancel an action in the current window.

[Gallery · window_dialog](../../gallery/src/api.rs#L187) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Dialog::new("保存更改", |_, _| "确认保存当前文档？")
        .width(px(360.))
        .on_ok(|_, w, cx| {
            Toast::new("已保存").show(w, cx);
            true
        })
        .on_cancel(|_, _, _| true)
        .trigger(Button::new("open").label("保存文档"))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Dialog::new("Save changes", |_, _| "Save the current document?")
        .width(px(360.))
        .on_ok(|_, w, cx| {
            Toast::new("Saved").show(w, cx);
            true
        })
        .on_cancel(|_, _, _| true)
        .trigger(Button::new("open").label("Save document"))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn is_open(w: &mut Window, cx: &mut App) -> bool
pub fn new<E: IntoElement>( title: impl Into<SharedString>, body: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn title(self, title: impl Into<SharedString>) -> Self
pub fn footer<E: IntoElement>( self, draw: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn width(self, width: Pixels) -> Self
pub fn w(self, width: impl Into<Pixels>) -> Self
pub fn sheet(self) -> Self
pub fn close_on_outside(self, enabled: bool) -> Self
pub fn overlay_closable(self, enabled: bool) -> Self
pub fn configure_dialog(self, f: impl Fn(Dialog) -> Dialog + 'static) -> Self
pub fn max_w(self, width: impl Into<Pixels>) -> Self
pub fn margin_top(self, top: impl Into<Pixels>) -> Self
pub fn centered(self) -> Self
pub fn overlay(self, visible: bool) -> Self
pub fn keyboard(self, enabled: bool) -> Self
pub fn close_button(self, visible: bool) -> Self
pub fn entrance(self, value: DialogEntrance) -> Self
pub fn button_props(self, props: DialogButtonProps) -> Self
pub fn content( self, draw: impl Fn(DialogContent, &mut Window, &mut App) -> DialogContent + 'static, ) -> Self
pub fn trigger(self, trigger: impl IntoElement) -> impl IntoElement
pub fn show(self, w: &mut Window, cx: &mut App) -> bool
```

## 事件 · Events

```text
pub fn on_enter(self, accept: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_ok( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_cancel( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_close( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
