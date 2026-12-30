# Menu · 窗口菜单

`elegant_ui::component::Menu`

## 使用与默认行为 · Usage and defaults

调用方给定菜单项，激活可用叶项才提交。打开菜单并选择视图。回调使用选项键显示通知。

Use stable command keys. Disabled rows cannot commit a selection. on_change reports activation of a leaf. Use Command when highlighting and confirming must be handled separately.

Open a menu and select a view.

[Gallery · menu](../../examples/gallery/api.rs#L170) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Button::new("view")
        .label("选择视图")
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("grid", "网格"),
                MenuItem::new("list", "列表"),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    Button::new("view")
        .label("Choose a view")
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("grid", "Grid"),
                MenuItem::new("list", "List"),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
```

</details>

Traits · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(items: Vec<MenuItem>) -> Self
pub fn show_at(self, at: Point<Pixels>, w: &mut Window, cx: &mut App) -> bool
```

## 事件 · Events

```text
pub fn on_change( self, callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
