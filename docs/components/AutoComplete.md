# AutoComplete · 自动补全

`elegant_ui::component::AutoComplete`

## 使用与默认行为 · Usage and defaults

提示项由宿主提供，输入文字和确认候选分开发送。输入前缀等待异步匹配。使用上下方向键选择，回车确认。

The host supplies suggestions. Changes start queries and confirmation accepts a match.

Type to filter suggestions and confirm a match.

[Gallery · auto_complete](../../examples/gallery/suite.rs#L295) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let input = w.use_keyed_state("query", cx, InputState::new);
    AutoComplete::new(&input)
        .items(["Fluent", "Fluent Light", "ElegantUI"])
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(input: &Entity<InputState>) -> Self
pub fn placeholder(self, value: impl Into<SharedString>) -> Self
pub fn item(self, item: impl Into<SharedString>) -> Self
pub fn items( self, items: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_confirm( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
