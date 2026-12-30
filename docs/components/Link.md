# Link · 链接

`elegant_ui::component::Link`

## 使用与默认行为 · Usage and defaults

无目标和回调时没有跳转动作。点击或聚焦后按 Enter 打开应用内说明。示例不访问外部网址。

Provide a trusted URL or an application callback. Without either the link is disabled.

Open the in-app explanation.

[Gallery · link](../../examples/gallery/general.rs#L54) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "链接";
    let child = Link::new("link")
        .label(text)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(click);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample(
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "Link";
    let child = Link::new("link")
        .label(text)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(click);
    child
}
```

</details>

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn href(self, href: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
