# Textarea · 多行输入框

`elegant_ui::component::Textarea`

## 使用与默认行为 · Usage and defaults

由 TextareaState 决定行数和原文，默认可编辑。输入多行备注，按 Enter 换行，查看实时字符数。

Keep TextareaState across frames. Configure rows on the state, set h for an explicit height and use token to render inline content.

Write a note and check the character count.

[Gallery · textarea](../../gallery/src/essentials.rs#L172) · [API](../../API.md) · [Index](README.md)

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
    let notes = w.use_keyed_state("notes", cx, TextareaState::new);
    div().w_full().h(px(108.)).child(
        Textarea::new(&notes)
            .placeholder("填写说明")
            .with_size(ControlSize::Medium)
            .disabled(false),
    )
}
```

<details>
<summary>English example</summary>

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
    let notes = w.use_keyed_state("notes", cx, TextareaState::new);
    div().w_full().h(px(108.)).child(
        Textarea::new(&notes)
            .placeholder("Enter a description")
            .with_size(ControlSize::Medium)
            .disabled(false),
    )
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn token<E: IntoElement>( self, draw: impl Fn(&InlineTokenContext, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn configure_input( self, configure: impl FnOnce(Textarea) -> Textarea, ) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn aria_label(self, label: impl Into<SharedString>) -> Self
pub fn role(self, role: impl Into<RoleOverride>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn bordered(self, bordered: bool) -> Self
pub fn h(self, height: impl Into<DefiniteLength>) -> Self
pub fn new(state: &Entity<TextareaState>) -> Self
pub fn label(self, name: impl Into<SharedString>) -> Self
pub fn placeholder(self, value: impl Into<SharedString>) -> Self
pub fn readonly(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_token_click( self, f: impl Fn(&InlineTokenClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_token_hover( self, f: impl Fn(&InlineTokenHoverEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
