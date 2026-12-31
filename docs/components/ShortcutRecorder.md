# ShortcutRecorder · 快捷键录制

`elegant_ui::component::ShortcutRecorder`

## 使用与默认行为 · Usage and defaults

调用方给定原始组合键，等待用户启动录制。点击后按组合键，松开主键提交。Esc 取消，退格键清空。只在示例内生效。

The application owns shortcut registration. Recording and validation do not install system hotkeys.

Record a key combination and clear it.

[Gallery · recorder](../../gallery/src/inputs.rs#L173) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    w.use_keyed_state("shortcut", cx, |_, cx| {
        ShortcutRecorder::new("Ctrl+Shift+P", cx)
            .with_size(ControlSize::Medium)
            .disabled(false)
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
