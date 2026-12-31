# AutoComplete · 自动补全

`elegant_ui::component::AutoComplete`

## 使用与默认行为 · Usage and defaults

提示项由宿主提供，组字时不确认候选。菜单按可用空间翻转、滚动。输入前缀等待异步匹配。使用上下方向键选择，回车确认。

IME preedit never confirms a suggestion. Results flip above the field or scroll to fit the viewport.

Type to filter suggestions and confirm a match.

[Gallery · auto_complete](../../gallery/src/suite.rs#L295) · [API](../../API.md) · [Index](README.md)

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
