# FontChooser · 字体选择器

`elegant_ui::component::FontChooser`

## 使用与默认行为 · Usage and defaults

由调用方提供当前字体与候选范围。打开本机已安装字体列表，用输入框筛选后点击预览。

The default constructor previews fonts. The role-aware constructor filters incompatible faces.

Select and preview an interface font.

[Gallery · fonts](../../examples/gallery/dialogs.rs#L50) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let chooser = w.use_keyed_state("fonts", cx, FontChooser::new);
    Dialog::new("选择字体", move |_, _| chooser.clone())
        .width(px(600.))
        .trigger(Button::new("choose").label("选择字体"))
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let chooser = w.use_keyed_state("fonts", cx, FontChooser::new);
    Dialog::new("Choose font", move |_, _| chooser.clone())
        .width(px(600.))
        .trigger(Button::new("choose").label("Choose font"))
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(w: &mut Window, cx: &mut Context<'_, Self>) -> Self
pub fn for_role( role: FontRole, w: &mut Window, cx: &mut Context<'_, Self>, ) -> Self
pub fn selected(&self) -> &str
```
