# Command · 命令面板

`elegant_ui::component::Command`

## 使用与默认行为 · Usage and defaults

初始没有条目，高亮与确认分离。按名称或关键词筛选命令，用上下键选择、回车执行。Esc 清空搜索或关闭面板。

Use header, footer and empty for custom slots. on_change reports the highlighted key. Only on_confirm executes a command.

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

Traits · `Sizable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn searchable(self, enabled: bool) -> Self
pub fn filterable(self, enabled: bool) -> Self
pub fn highlight_matches(self, enabled: bool) -> Self
pub fn aria_label(self, text: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn max_h(self, height: impl Into<DefiniteLength>) -> Self
pub fn separator(self) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn bordered(self, enabled: bool) -> Self
pub fn header<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn footer<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn empty<E: IntoElement>( self, draw: impl Fn(&CommandState, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn new(state: &Entity<CommandState>) -> Self
pub fn item(self, item: CommandItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = CommandItem>) -> Self
pub fn group( self, title: impl Into<SharedString>, items: impl IntoIterator<Item = CommandItem>, ) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn height(self, value: Pixels) -> Self
pub fn max_height(self, value: Pixels) -> Self
```

## 事件 · Events

```text
pub fn on_query(self, f: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self
pub fn on_cancel(self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self
pub fn on_select( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
