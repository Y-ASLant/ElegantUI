# SpeechButton · 语音输入

`elegant_ui::component::SpeechButton`

## 使用与默认行为 · Usage and defaults

识别状态由实体提供，音频和识别器由宿主提供。点击语音按钮启动本地模拟，再次点击停止。使用固定句子，不读取麦克风。

Provide an audio source and recognizer. Gallery uses simulated input.

Try the simulated recognizer without using the microphone.

[Gallery · speech_input](../../examples/gallery/communication.rs#L292) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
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
