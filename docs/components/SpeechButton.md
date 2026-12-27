# SpeechButton · 语音输入

`elegant_ui::component::SpeechButton`

## 使用与默认行为 · Usage and defaults

Provide an audio source and recognizer. Gallery uses simulated input.

点击语音按钮启动本地模拟，再次点击停止。使用固定句子，不读取麦克风。

[Gallery · speech_input](../../examples/gallery/communication.rs#L286) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<SpeechState>) -> SpeechButton
pub fn show_when_unsupported(self, show: bool) -> SpeechButton
```
