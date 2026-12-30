# Tooltip · 自定义提示

`elegant_ui::component::Tooltip`

## 使用与默认行为 · Usage and defaults

触发后显示，移出后关闭。悬停查看带图标的提示内容，点击切换提示文字。

Attach to a trigger and keep keyboard equivalents available without hover.

Hover over the trigger to see formatted help.

[Gallery · rich_tooltip](../../examples/gallery/integrations.rs#L605) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    kit::base::Button::new("hint")
        .child("查看详情")
        .tooltip(|w, cx| {
            Tooltip::element(|_, _| div().child("只读预览，修改不会保存。")).build(w, cx)
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    kit::base::Button::new("hint")
        .child("View details")
        .tooltip(|w, cx| {
            Tooltip::element(|_, _| {
                div().child("Read-only preview. Changes will not be saved.")
            })
            .build(w, cx)
        })
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<Text>) -> Tooltip
pub fn element<E, F>(builder: F) -> Tooltip where E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn action( self, action: &(dyn Action + 'static), context: Option<&str>, ) -> Tooltip
pub fn key_binding(self, key_binding: Option<Kbd>) -> Tooltip
pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView
```
