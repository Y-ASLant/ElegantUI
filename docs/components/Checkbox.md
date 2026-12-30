# Checkbox · 复选框

`elegant_ui::component::Checkbox`

## 使用与默认行为 · Usage and defaults

未选中，半选需要显式设置。切换图片和文档。全选项会显示部分选中状态，按空格也可以切换。

Unchecked by default. Use indeterminate for a partially selected group.

Change a checked or mixed value.

[Gallery · checkbox](../../examples/gallery/essentials.rs#L73) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample(
    checked: bool,
    changed: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let text = "复选框";
    let child = Checkbox::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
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
    let text = "Checkbox";
    let child = Checkbox::new("choice")
        .label(text)
        .checked(checked)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(changed);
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
pub fn role(self, role: Role) -> Self
pub fn indeterminate(self, mixed: bool) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, callback: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
