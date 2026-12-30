# Questionnaire · 问卷

`elegant_ui::component::Questionnaire`

## 使用与默认行为 · Usage and defaults

由问卷实体保存步骤与答案，提交由宿主处理。完成两个问题，测试必填校验、上一步和提交。答案仅在示例内保存。

Kit owns step state and validation. Handle submission in the application.

Choose answers and submit a short survey.

[Gallery · questionnaire](../../examples/gallery/communication.rs#L217) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
