# RadioGroup · 单选框

`elegant_ui::component::RadioGroup`

## 使用与默认行为 · Usage and defaults

按子项状态导航，跳过不可用项。选择显示密度，使用方向键切换选项。禁用项会被跳过。

Groups radio controls for keyboard traversal. Keep related options in one group.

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

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> RadioGroup
pub fn axis(self, axis: Axis) -> RadioGroup
```
