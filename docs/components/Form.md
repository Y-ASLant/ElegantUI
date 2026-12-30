# Form · 表单

`elegant_ui::component::Form`

## 使用与默认行为 · Usage and defaults

字段按传入顺序排列，提交和输入变更分开。留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

Add fields in reading order. Submit actions are separate from field changes.

Submit an empty name to see validation, then correct it and save.

[Gallery · form](../../examples/gallery/essentials.rs#L200) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let name = w.use_keyed_state("project-name", cx, InputState::new);
    let invalid = name.read(cx).value().trim().is_empty();
    let submitted = w.use_keyed_state("submitted", cx, |_, _| false);
    let error = invalid && *submitted.read(cx);
    let field = FormField::new()
        .label("项目名称")
        .required(true)
        .when(error, |f| f.error("请输入项目名称"))
        .child(
            TextField::new(&name)
                .label("项目名称")
                .invalid(error)
                .on_change(|_, w, _| w.refresh()),
        );
    Form::new("project")
        .child(field)
        .with_size(ControlSize::Medium)
        .on_submit("保存", move |w, cx| {
            submitted.update(cx, |flag, _| *flag = true);
            if !name.read(cx).value().trim().is_empty() {
                Toast::new("已保存").show(w, cx);
            }
            w.refresh();
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let name = w.use_keyed_state("project-name", cx, InputState::new);
    let invalid = name.read(cx).value().trim().is_empty();
    let submitted = w.use_keyed_state("submitted", cx, |_, _| false);
    let error = invalid && *submitted.read(cx);
    let field = FormField::new()
        .label("Project name")
        .required(true)
        .when(error, |f| f.error("Enter a project name"))
        .child(
            TextField::new(&name)
                .label("Project name")
                .invalid(error)
                .on_change(|_, w, _| w.refresh()),
        );
    Form::new("project")
        .child(field)
        .with_size(ControlSize::Medium)
        .on_submit("Save", move |w, cx| {
            submitted.update(cx, |flag, _| *flag = true);
            if !name.read(cx).value().trim().is_empty() {
                Toast::new("Saved").show(w, cx);
            }
            w.refresh();
        })
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn vertical(id: impl Into<ElementId>) -> Self
pub fn layout(self, layout: Axis) -> Self
pub fn label_text_size(self, size: Rems) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn horizontal(self, label_width: Pixels) -> Self
pub fn label_layout(self, axis: Axis) -> Self
pub fn label_width(self, width: Pixels) -> Self
pub fn children(self, fields: impl IntoIterator<Item = FormField>) -> Self
pub fn columns(self, count: usize) -> Self
pub fn child(self, field: FormField) -> Self
pub fn field( self, label: impl Into<SharedString>, control: impl IntoElement, ) -> Self
pub fn footer(self, view: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_submit( self, label: impl Into<SharedString>, submit: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
```
