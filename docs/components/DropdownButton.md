# DropdownButton · 下拉按钮

`elegant_ui::component::DropdownButton`

## 使用与默认行为 · Usage and defaults

主按钮和菜单分别触发，未选择时不提交菜单键。使用右侧箭头选择导出格式，点击左侧主操作预览结果。不会写入文件。

Supply keyed items and on_change for a Fluent menu. For a Kit popup, provide dropdown_menu and optionally a primary button with its own action.

Choose an export format and activate the primary action.

[Gallery · dropdown_button](../../gallery/src/controls.rs#L190) · [API](../../API.md) · [Index](README.md)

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
    let format = w.use_keyed_state("format", cx, |_, _| SharedString::from("PNG"));
    let selected = format.read(cx).clone();
    DropdownButton::new("export")
        .label(format!("导出为 {selected}"))
        .items(["PNG", "SVG"].map(|kind| MenuItem::new(kind, kind)))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(move |_, w, cx| {
            Toast::new(selected.to_string()).show(w, cx);
        })
        .on_change(move |v, w, cx| {
            format.update(cx, |s, _| *s = v.clone());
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
    let format = w.use_keyed_state("format", cx, |_, _| SharedString::from("PNG"));
    let selected = format.read(cx).clone();
    DropdownButton::new("export")
        .label(format!("Export as {selected}"))
        .items(["PNG", "SVG"].map(|kind| MenuItem::new(kind, kind)))
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(move |_, w, cx| {
            Toast::new(selected.to_string()).show(w, cx);
        })
        .on_change(move |v, w, cx| {
            format.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn button(self, button: GroupButton) -> Self
pub fn dropdown_menu( self, build: impl Fn(PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static, ) -> Self
pub fn dropdown_menu_with_anchor( self, anchor: impl Into<Anchor>, build: impl Fn(PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static, ) -> Self
pub fn outline(self) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, icon: impl Into<SharedString>) -> Self
pub fn menu_accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn variant(self, tone: Tone) -> Self
pub fn item(self, item: MenuItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = MenuItem>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
