# StatusBar · 状态栏

`elegant_ui::component::StatusBar`

## 使用与默认行为 · Usage and defaults

左右区域由宿主填充。点击右侧的连接状态切换离线和已连接。仅在当前会话生效。

Place current status and optional controls in separate slots.

Inspect the document state and toggle the connection.

[Gallery · status_bar](../../examples/gallery/general.rs#L245) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    StatusBar::new().left("草稿").right("已连接")
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    StatusBar::new().left("Draft").right("Connected")
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new() -> StatusBar
pub fn left(self, child: impl IntoElement) -> StatusBar
pub fn right(self, child: impl IntoElement) -> StatusBar
```
