# Questionnaire · 问卷

`elegant_ui::component::Questionnaire`

## 使用与默认行为 · Usage and defaults

由问卷实体保存步骤与答案，提交由宿主处理。完成两个问题，测试必填校验、上一步和提交。答案仅在示例内保存。

Kit owns step state and validation. Handle submission in the application.

Choose answers and submit a short survey.

[Gallery · questionnaire](../../gallery/src/communication.rs#L214) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("survey", cx, |_, cx| {
        QuestionnaireState::new(
            vec![
                QuestionnaireItemDefinition::new("density", "布局密度")
                    .with_required(true)
                    .with_choice(QuestionnaireChoiceDefinition::new("compact", "紧凑"))
                    .with_choice(QuestionnaireChoiceDefinition::new("normal", "标准")),
            ],
            cx,
        )
        .expect("distinct item keys")
    });
    div().w_full().child(
        Questionnaire::new(&state)
            .with_size(ControlSize::Medium)
            .on_submit(|_, w, cx| {
                Toast::new("已提交").show(w, cx);
            }),
    )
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
    let state = w.use_keyed_state("survey", cx, |_, cx| {
        QuestionnaireState::new(
            vec![
                QuestionnaireItemDefinition::new("density", "Layout density")
                    .with_required(true)
                    .with_choice(QuestionnaireChoiceDefinition::new("compact", "Compact"))
                    .with_choice(QuestionnaireChoiceDefinition::new("normal", "Standard")),
            ],
            cx,
        )
        .expect("distinct item keys")
    });
    div().w_full().child(
        Questionnaire::new(&state)
            .with_size(ControlSize::Medium)
            .on_submit(|_, w, cx| {
                Toast::new("Submitted").show(w, cx);
            }),
    )
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<QuestionnaireState>) -> Self
```

## 事件 · Events

```text
pub fn on_submit( self, f: impl Fn(&QuestionnaireSubmission, &mut Window, &mut App) + 'static, ) -> Self
```
