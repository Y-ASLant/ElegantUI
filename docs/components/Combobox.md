# Combobox · 可搜索选择框

`elegant_ui::component::Combobox`

## 使用与默认行为 · Usage and defaults

Search is enabled by the state helper. A custom render_trigger owns its contents, including the clear button. Listen for committed keys separately from free text. Enable variable_item_height(true) for individually sized rows.

按名称或英文标识搜索城市。用方向键选择，回车确认，Esc 关闭。

[Gallery · combobox](../../examples/gallery/essentials.rs#L147) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let city = w.use_keyed_state("city", cx, |w, cx| {
        Combobox::state(
            [
                ComboItem::new("bj", "北京"),
                ComboItem::new("sh", "上海"),
                ComboItem::new("cd", "成都"),
            ],
            w,
            cx,
        )
    });
    Combobox::new(&city)
        .placeholder("选择城市")
        .search_placeholder("搜索城市")
        .clearable(true)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(|keys, _, _| println!("已选择 {keys:?}"))
}
```

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn variable_item_height(self, variable: bool) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn cleanable(self, enabled: bool) -> Self
pub fn empty<E: IntoElement + 'static>( self, draw: impl Fn(&mut Window, &App) -> E + 'static, ) -> Self
pub fn render_trigger<E: IntoElement + 'static>( self, draw: impl Fn(&ComboboxTriggerContext<'_, SearchableVec<ComboItem>>, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn state( items: impl IntoIterator<Item = ComboItem>, w: &mut Window, cx: &mut Context<'_, ComboboxState>, ) -> ComboboxState
pub fn new(state: &Entity<ComboboxState>) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
pub fn empty_text(self, text: impl Into<SharedString>) -> Self
pub fn menu_max_h(self, height: Pixels) -> Self
pub fn menu_width(self, width: impl Into<Length>) -> Self
pub fn highlight_matches(self, enabled: bool) -> Self
pub fn check_icon(self, name: &str) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn footer<E: IntoElement + 'static>( self, build: impl Fn(&mut Window, &mut App) -> E + 'static, ) -> Self
pub fn clearable(self, enabled: bool) -> Self
```

## 事件 · Events

```text
pub fn on_open_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
