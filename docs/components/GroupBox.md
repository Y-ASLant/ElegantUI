# GroupBox · 分组框

`elegant_ui::component::GroupBox`

## 使用与默认行为 · Usage and defaults

由宿主组合标题和内容。切换自动同步。外框为标题和一组相关控件提供边界。

Keep grouped controls in a titled container and choose a visual variant.

Group related content under a heading.

[Gallery · group_box](../../examples/gallery/general.rs#L126) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    GroupBox::new().title("基本信息").child("已登录")
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    GroupBox::new()
        .title("Basic information")
        .child("Signed in")
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new() -> GroupBox
pub fn id(self, id: impl Into<ElementId>) -> GroupBox
pub fn title(self, title: impl IntoElement) -> GroupBox
pub fn title_style(self, style: StyleRefinement) -> GroupBox
pub fn content_style(self, style: StyleRefinement) -> GroupBox
pub fn footer(self, footer: impl IntoElement) -> GroupBox
```
