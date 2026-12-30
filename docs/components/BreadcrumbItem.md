# BreadcrumbItem · 面包屑

`elegant_ui::component::BreadcrumbItem`

## 使用与默认行为 · Usage and defaults

可用祖先项可覆盖组回调。点击工作区返回上一级，再进入草稿。选择事件返回稳定路径键。

An enabled ancestor can own its on_click action. In that case the group does not dispatch a second navigation request.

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

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
