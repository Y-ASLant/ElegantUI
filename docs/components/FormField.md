# FormField · 表单

`elegant_ui::component::FormField`

## 使用与默认行为 · Usage and defaults

内容由字段构造器提供，错误与必填标记按需显示。留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

Pair an accessible label with a child control. Keep validation errors with the field.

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

## 构造与属性 · Construction and properties

```text
pub fn new() -> Field
pub fn label(self, label: impl Into<FieldBuilder>) -> Field
pub fn label_indent(self, indent: bool) -> Field
pub fn label_fn<F, E>(self, label: F) -> Field where E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn description(self, description: impl Into<FieldBuilder>) -> Field
pub fn description_fn<F, E>(self, description: F) -> Field where E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn error(self, error: impl Into<SharedString>) -> Field
pub fn visible(self, visible: bool) -> Field
pub fn required(self, required: bool) -> Field
pub fn items_start(self) -> Field
pub fn items_end(self) -> Field
pub fn items_center(self) -> Field
pub fn col_span(self, col_span: u16) -> Field
pub fn col_start(self, col_start: i16) -> Field
pub fn col_end(self, col_end: i16) -> Field
```
