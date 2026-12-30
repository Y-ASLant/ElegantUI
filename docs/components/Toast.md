# Toast · 通知

`elegant_ui::component::Toast`

## 使用与默认行为 · Usage and defaults

调用 show 后展示，成功默认 3 秒，其他默认 5 秒。点击触发不同类型的通知。悬停可暂停自动关闭。

Show through the root overlay. An action can dismiss or update the notice.

Show a short notification in the current window.

[Gallery · toast](../../examples/gallery/samples.rs#L1965) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: Toast| item;
    Button::new("notify")
        .label("发送通知")
        .on_click(move |_, w, cx| {
            configure(Toast::new("文档已保存").title("提示")).show(w, cx);
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: Toast| item;
    Button::new("notify")
        .label("Send notification")
        .on_click(move |_, w, cx| {
            configure(Toast::new("Document saved").title("Tip")).show(w, cx);
        })
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<String>) -> Self
pub fn title(self, title: impl Into<String>) -> Self
pub fn variant(self, kind: ToastKind) -> Self
pub fn duration(self, duration: Duration) -> Self
pub fn action( self, text: impl Into<String>, click: impl Fn(&mut Window, &mut App) + 'static, ) -> Self
pub fn show(self, w: &mut Window, cx: &mut App) -> Option<u64>
```
