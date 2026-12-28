# Toast · 通知

`elegant_ui::component::Toast`

## 使用与默认行为 · Usage and defaults

Show through the root overlay. An action can dismiss or update the notice.

点击触发不同类型的通知。悬停可暂停自动关闭。

[Gallery · toast](../../examples/gallery/samples.rs#L1959) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<String>) -> Self
pub fn title(self, title: impl Into<String>) -> Self
pub fn variant(self, kind: ToastKind) -> Self
pub fn duration(self, duration: Duration) -> Self
pub fn action( self, text: impl Into<String>, click: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
pub fn show(self, w: &mut Window, cx: &mut App) -> Option<u64>
```
