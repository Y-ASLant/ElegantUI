# SearchField · 搜索框

`elegant_ui::component::SearchField`

## 使用与默认行为 · Usage and defaults

初始查询由宿主提供，空闲且无文本时可显示快捷键。输入名称筛选示例。点开详情后按 Ctrl+F 聚焦此框，输入后可点击清除按钮。

The shortcut hint is only visible while the field is empty and unfocused.

Filter files as you type and clear the query to show every result.

[Gallery · search_field](../../examples/gallery/api.rs#L322) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(input: &Entity<InputState>) -> impl IntoElement {
    let text = "搜索文件名称";
    let child = SearchField::new(input)
        .placeholder(text)
        .with_size(ControlSize::Medium)
        .disabled(false);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample(input: &Entity<InputState>) -> impl IntoElement {
    let text = "Search files";
    let child = SearchField::new(input)
        .placeholder(text)
        .with_size(ControlSize::Medium)
        .disabled(false);
    child
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn token<E: IntoElement>( self, draw: impl Fn(&InlineTokenContext, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn configure_input(self, configure: impl FnOnce(Input) -> Input) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn aria_label(self, label: impl Into<SharedString>) -> Self
pub fn role(self, role: impl Into<RoleOverride>) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn context_menu( self, build: impl Fn(NativeMenu, &mut Window, &mut App) -> NativeMenu + 'static, ) -> Self
pub fn new(state: &Entity<InputState>) -> Self
pub fn placeholder(self, text: impl Into<SharedString>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn shortcut(self, keys: impl Into<SharedString>) -> Self
pub fn clearable(self, enabled: bool) -> Self
pub fn readonly(self, readonly: bool) -> Self
```

## 事件 · Events

```text
pub fn on_token_click( self, f: impl Fn(&InlineTokenClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_token_hover( self, f: impl Fn(&InlineTokenHoverEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_paste( self, handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_event( self, f: impl Fn(&InputEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
