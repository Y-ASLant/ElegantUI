# Accordion · 手风琴

`elegant_ui::component::Accordion`

## 使用与默认行为 · Usage and defaults

默认单开，未指定展开键时读取子项 open。点击标题或使用键盘展开内容。展开一项时收起另一项，再次点击可全部折叠。

Store expanded keys in the host. Explicit group keys override individual open flags. on_toggle_click receives indices in display order.

Expand sections and try single and multiple selection.

[Gallery · accordion](../../examples/gallery/controls.rs#L90) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn items(self, items: impl IntoIterator<Item = AccordionItem>) -> Self
pub fn item(self, item: AccordionItem) -> Self
pub fn bordered(self, bordered: bool) -> Self
pub fn multiple(self, multiple: bool) -> Self
pub fn expanded( self, keys: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
```

## 事件 · Events

```text
pub fn on_toggle_click( self, callback: impl Fn(&[usize], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, change: impl Fn(&[SharedString], &mut Window, &mut App) + 'static, ) -> Self
```
