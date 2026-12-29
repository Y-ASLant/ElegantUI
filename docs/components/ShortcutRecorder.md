# ShortcutRecorder · 快捷键录制

`elegant_ui::component::ShortcutRecorder`

## 使用与默认行为 · Usage and defaults

The application owns shortcut registration. Recording and validation do not install system hotkeys.

点击后按组合键，松开主键提交。Esc 取消，退格键清空。只在示例内生效。

[Gallery · recorder](../../examples/gallery/inputs.rs#L147) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    w.use_keyed_state("shortcut", cx, |_, cx| {
        ShortcutRecorder::new("Ctrl+Shift+P", cx)
    })
}
```

Traits · `Sizable` · `Disableable` · `Focusable`

## 构造与属性 · Construction and properties

```text
pub fn new(value: impl Into<String>, cx: &mut Context<'_, Self>) -> Self
pub fn value(&self) -> &str
pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<'_, Self>)
pub fn set_value( &mut self, value: impl Into<String>, cx: &mut Context<'_, Self>, )
pub fn active(&self) -> bool
```
