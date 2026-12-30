# Radio · 单选框

`elegant_ui::component::Radio`

## 使用与默认行为 · Usage and defaults

未选中，宿主维护组内互斥。选择显示密度，使用方向键切换选项。禁用项会被跳过。

Unchecked by default. Keep the selected key in the parent and group related choices.

Choose a density with the arrow keys. Disabled options are skipped.

[Gallery · radio](../../examples/gallery/essentials.rs#L109) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    checked: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "单选框";
    let child = Radio::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
    let child = RadioGroup::new("choices").child(child);
    child
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample(
    checked: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "Radio buttons";
    let child = Radio::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
    let child = RadioGroup::new("choices").child(child);
    child
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn checked(self, value: bool) -> Self
pub fn track_focus(self, handle: &FocusHandle) -> Self
pub fn tab_index(self, index: isize) -> Self
pub fn tab_stop(self, enabled: bool) -> Self
pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn tooltip(self, tip: impl Into<SharedString>) -> Self
pub fn tooltip_show_delay(self, delay: Duration) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
