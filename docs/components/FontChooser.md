# FontChooser · 字体选择器

`elegant_ui::component::FontChooser`

## 使用与默认行为 · Usage and defaults

由调用方提供当前字体与候选范围。打开本机已安装字体列表，用输入框筛选后点击预览。

The default constructor previews fonts. The role-aware constructor filters incompatible faces.

Select and preview an interface font.

[Gallery · fonts](../../gallery/src/dialogs.rs#L50) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
