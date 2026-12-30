# Toolbar · 分组工具栏

`elegant_ui::component::Toolbar`

## 使用与默认行为 · Usage and defaults

默认小号，子控件保留各自操作。点击工具栏中的按钮切换编辑状态，工具组共享控件尺寸。

Group related actions together and provide accessible names for icon-only buttons.

Activate related text formatting actions.

[Gallery · toolbar_group](../../examples/gallery/integrations.rs#L562) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Toolbar::new("tools")
        .child(
            ToolbarGroup::new("text")
                .label("文字样式")
                .child(Button::new("bold").label("加粗"))
                .child(Button::new("italic").label("倾斜")),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Toolbar::new("tools")
        .child(
            ToolbarGroup::new("text")
                .label("Text style")
                .child(Button::new("bold").label("Bold"))
                .child(Button::new("italic").label("Italic")),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Toolbar
pub fn disabled(self, disabled: bool) -> Toolbar
pub fn child(self, child: impl Sizable + IntoElement + 'static) -> Toolbar
pub fn children<T>(self, children: impl IntoIterator<Item = T>) -> Toolbar where T: Sizable + IntoElement + 'static,
pub fn content(self, content: impl IntoElement) -> Toolbar
pub fn contents(self, contents: impl IntoIterator<Item = AnyElement>) -> Toolbar
```
