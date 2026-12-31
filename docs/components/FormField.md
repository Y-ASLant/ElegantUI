# FormField · 表单

`elegant_ui::component::FormField`

## 使用与默认行为 · Usage and defaults

必填标记仅作提示，字段组关联名称与必填说明。非空错误通过状态区域报告。留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

Group the field label, required hint and validation status with the control. The host validates the value.

Submit an empty name to see validation, then correct it and save.

[Gallery · form](../../gallery/src/essentials.rs#L200) · [API](../../API.md) · [Index](README.md)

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

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
pub fn new() -> Self
pub fn label(self, label: impl Into<FieldBuilder>) -> Self
pub fn label_fn<F, E>(self, label: F) -> Self where E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn description_fn<F, E>(self, description: F) -> Self where E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn required(self, value: bool) -> Self
pub fn error(self, error: impl Into<SharedString>) -> Self
pub fn label_indent(self, indent: bool) -> Self
pub fn description(self, description: impl Into<FieldBuilder>) -> Self
pub fn visible(self, visible: bool) -> Self
pub fn col_span(self, col_span: u16) -> Self
pub fn col_start(self, col_start: i16) -> Self
pub fn col_end(self, col_end: i16) -> Self
pub fn items_start(self) -> Self
pub fn items_center(self) -> Self
pub fn items_end(self) -> Self
```
