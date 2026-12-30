# Breadcrumb · 面包屑

`elegant_ui::component::Breadcrumb`

## 使用与默认行为 · Usage and defaults

最后一项代表当前页，祖先项可激活。点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。

The final crumb denotes the current location. Ancestors request navigation by key.

Follow a path and return to a parent folder.

[Gallery · breadcrumb](../../examples/gallery/general.rs#L25) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Breadcrumb::new("folder")
        .item(BreadcrumbItem::new("root", "工作区"))
        .item(BreadcrumbItem::new("drafts", "草稿"))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(|key, w, cx| {
            Toast::new(key.to_string()).show(w, cx);
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Breadcrumb::new("folder")
        .item(BreadcrumbItem::new("root", "Workspace"))
        .item(BreadcrumbItem::new("drafts", "Draft"))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(|key, w, cx| {
            Toast::new(key.to_string()).show(w, cx);
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn child(self, item: impl Into<BreadcrumbItem>) -> Self
pub fn children( self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, item: BreadcrumbItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
