# AccordionItem · 手风琴

`elegant_ui::component::AccordionItem`

## 使用与默认行为 · Usage and defaults

初始关闭，未指定无障碍名称时使用标题。点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。

Set open for the initial row description, or supply expanded keys on the group. Use title, title_style and content_style to customize each row. Use accessibility_label for custom headers and accessibility_id for a stable automation identifier.

Expand sections and try single and multiple selection.

[Gallery · accordion](../../gallery/src/controls.rs#L90) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("sections", cx, |_, _| vec![SharedString::from("general")]);
    let expanded = state.read(cx).clone();
    Accordion::new("settings")
        .expanded(expanded)
        .item(AccordionItem::new("general", "常规", "应用语言与启动选项"))
        .item(AccordionItem::new("advanced", "高级", "渲染设备与缓存"))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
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
    let state = w.use_keyed_state("sections", cx, |_, _| vec![SharedString::from("general")]);
    let expanded = state.read(cx).clone();
    Accordion::new("settings")
        .expanded(expanded)
        .item(AccordionItem::new(
            "general",
            "General",
            "App language and startup options",
        ))
        .item(AccordionItem::new(
            "advanced",
            "Advanced",
            "Renderer and cache",
        ))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
}
```

</details>

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn title(self, title: impl IntoElement) -> Self
pub fn open(self, value: bool) -> Self
pub fn title_style(self, style: StyleRefinement) -> Self
pub fn content_style(self, style: StyleRefinement) -> Self
pub fn hover(self, f: impl FnOnce(StyleRefinement) -> StyleRefinement) -> Self
pub fn new( key: impl Into<SharedString>, label: impl Into<SharedString>, body: impl IntoElement, ) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn disabled(self, value: bool) -> Self
```
