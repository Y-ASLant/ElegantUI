# Button · 按钮

`elegant_ui::component::Button`

## 使用与默认行为 · Usage and defaults

普通按钮，内容与图标均可选，加载时阻止重复激活。主按钮强调关键操作，普通按钮用于次要操作。点击可查看反馈。

Plain, medium and enabled. Loading suppresses duplicate activation. Give icon-only actions an accessible label.

Trigger an action with a primary or standard button.

[Gallery · button](../../examples/gallery/samples.rs#L1761) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "新建项目";
    let child = Button::new("action")
        .label(text)
        .variant(Tone::Accent)
        .loading(false)
        .corner_radius(px(6.0))
        .icon("CheckIcon")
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
    let text = "New project";
    let child = Button::new("action")
        .label(text)
        .variant(Tone::Accent)
        .loading(false)
        .corner_radius(px(6.0))
        .icon("CheckIcon")
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(click);
    child
}
```

</details>

Traits · `Sizable` · `Disableable` · `Selectable`

## 构造与属性 · Construction and properties

```text
pub fn track_focus(self, handle: &FocusHandle) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn tab_stop(self, enabled: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tooltip(self, tip: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
pub fn tooltip_placement(self, placement: Placement) -> Self
pub fn tooltip_with_action( self, tip: impl Into<SharedString>, action: &dyn Action, context: Option<&str>, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, glyph: impl Into<SharedString>) -> Self
pub fn icon_size(self, size: Pixels) -> Self
pub fn outline(self) -> Self
pub fn active( self, style: impl FnOnce(StyleRefinement) -> StyleRefinement, ) -> Self
pub fn rounded(self, radius: impl Into<ButtonRounded>) -> Self
pub fn toggled(self, value: bool) -> Self
pub fn compact(self) -> Self
pub fn role(self, role: Role) -> Self
pub fn dropdown_caret(self, show: bool) -> Self
pub fn loading_icon(self, name: impl Into<SharedString>) -> Self
pub fn aria_expanded(self, value: bool) -> Self
pub fn aria_selected(self, value: bool) -> Self
pub fn preview_state(self, value: PreviewState) -> Self
pub fn corner_radius(self, value: Pixels) -> Self
pub fn accent(self, value: Hsla) -> Self
pub fn variant(self, tone: Tone) -> Self
pub fn loading(self, loading: bool) -> Self
```

## 事件 · Events

```text
pub fn on_hover( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_click( self, click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
