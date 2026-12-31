# SpeechButton · 语音输入

`elegant_ui::component::SpeechButton`

## 使用与默认行为 · Usage and defaults

识别状态由实体提供，音频和识别器由宿主提供。点击语音按钮启动本地模拟，再次点击停止。使用固定句子，不读取麦克风。

Provide an audio source and recognizer. Gallery uses simulated input.

Try the simulated recognizer without using the microphone.

[Gallery · speech_input](../../gallery/src/communication.rs#L289) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("voice", cx, |_, cx| {
        SpeechState::new(cx).system_fallback(false)
    });
    SpeechButton::new(&state)
        .show_when_unsupported(true)
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<SpeechState>) -> SpeechButton
pub fn show_when_unsupported(self, show: bool) -> SpeechButton
```
