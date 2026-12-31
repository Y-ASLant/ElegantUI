# CommandItem · 命令面板

`elegant_ui::component::CommandItem`

## 使用与默认行为 · Usage and defaults

宿主提供稳定键与文字，禁用项不可确认。按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。

Keep a stable command key. Use label for filtering and child to render custom content. Disabled commands cannot be confirmed.

Filter commands. Move the highlight and press Enter to run one.

[Gallery · command](../../gallery/src/advanced.rs#L301) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("commands", cx, CommandState::new);
    Command::new(&state)
        .placeholder("搜索命令")
        .item(CommandItem::new("new", "新建文件"))
        .item(CommandItem::new("save", "保存文档"))
        .height(px(132.))
        .with_size(ControlSize::Medium)
        .on_confirm(|key, w, cx| {
            Toast::new(format!("执行 {key}")).show(w, cx);
        })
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
    let state = w.use_keyed_state("commands", cx, CommandState::new);
    Command::new(&state)
        .placeholder("Find a command")
        .item(CommandItem::new("new", "New file"))
        .item(CommandItem::new("save", "Save document"))
        .height(px(132.))
        .with_size(ControlSize::Medium)
        .on_confirm(|key, w, cx| {
            Toast::new(format!("Run {key}")).show(w, cx);
        })
}
```

</details>

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn child<E: IntoElement>( self, build: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: &str) -> Self
pub fn keywords( self, values: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn checked(self, value: bool) -> Self
pub fn action(self, action: Box<dyn Action>) -> Self
```
