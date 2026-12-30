# Editor · 代码编辑器

`elegant_ui::component::Editor`

## 使用与默认行为 · Usage and defaults

原文来自 EditorState，默认可编辑，语言服务由宿主提供。编辑示例代码，试用缩进、撤销和查找。可切换只读模式或还原示例。

Keep an EditorState alive. Syntax highlighting is a default feature that can be disabled. Language services such as rename and signature help require providers registered by the host.

Edit Rust source in a window with line numbers and search.

[Gallery · editor](../../examples/gallery/advanced.rs#L167) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("editor", cx, |w, cx| {
        EditorState::new(w, cx).default_value("fn main() {}")
    });
    div().w_full().h(px(136.)).child(
        Editor::new(&state)
            .label("编辑源码")
            .with_size(ControlSize::Medium)
            .disabled(false),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("editor", cx, |w, cx| {
        EditorState::new(w, cx).default_value("fn main() {}")
    });
    div().w_full().h(px(136.)).child(
        Editor::new(&state)
            .label("Edit source")
            .with_size(ControlSize::Medium)
            .disabled(false),
    )
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn configure_input(self, configure: impl FnOnce(Editor) -> Editor) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn aria_label(self, label: impl Into<SharedString>) -> Self
pub fn role(self, role: impl Into<RoleOverride>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
pub fn new(state: &Entity<EditorState>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn readonly(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
