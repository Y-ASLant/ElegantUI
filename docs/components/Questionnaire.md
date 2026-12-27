# Questionnaire · 问卷

`elegant_ui::component::Questionnaire`

## 使用与默认行为 · Usage and defaults

Kit owns step state and validation. Handle submission in the application.

完成两个问题，测试必填校验、上一步和提交。答案仅在示例内保存。

[Gallery · questionnaire](../../examples/gallery/communication.rs#L211) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<QuestionnaireState>) -> Self
```

## 事件 · Events

```text
pub fn on_submit( self, f: impl Fn(&QuestionnaireSubmission, &mut Window, &mut App) + 'static, ) -> Self
```
