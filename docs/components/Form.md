# Form · 表单

`elegant_ui::component::Form`

## 使用与默认行为 · Usage and defaults

字段按传入顺序排列，组字和编辑不会触发表单提交。留空提交可查看校验提示。填写名称后按 Enter 或点击保存。

Add fields in reading order. Enter submits after composition ends, unless a child handles it.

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
pub fn children( self, fields: impl IntoIterator<Item = impl Into<Field>>, ) -> Self
pub fn columns(self, count: usize) -> Self
pub fn child(self, field: impl Into<Field>) -> Self
pub fn field( self, label: impl Into<SharedString>, control: impl IntoElement, ) -> Self
pub fn footer(self, view: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_submit( self, label: impl Into<SharedString>, submit: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
```
