# Sheet · 多方向抽屉

`elegant_ui::component::Sheet`

## 使用与默认行为 · Usage and defaults

由窗口打开，方向和尺寸可配置。选择弹出方向，打开后可调整尺寸，使用遮罩或 Esc 关闭。

Attach a sheet to the current window. Choose placement and size in the host.

Choose which side to open and drag the edge to resize.

[Gallery · side_sheet](../../examples/gallery/integrations.rs#L342) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: Sheet| item;
    Button::new("sheet")
        .label("打开抽屉")
        .on_click(move |_, w, cx| {
            let configure = configure.clone();
            w.open_sheet_at(Placement::Right, cx, move |sheet: Sheet, _, _| {
                configure(sheet.title("详情").size(px(300.)))
                    .child("草稿")
                    .footer(
                        Button::new("done")
                            .label("完成")
                            .on_click(|_, w, cx| w.close_sheet(cx)),
                    )
            });
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: Sheet| item;
    Button::new("sheet")
        .label("Open sheet")
        .on_click(move |_, w, cx| {
            let configure = configure.clone();
            w.open_sheet_at(Placement::Right, cx, move |sheet: Sheet, _, _| {
                configure(sheet.title("Details").size(px(300.)))
                    .child("Draft")
                    .footer(
                        Button::new("done")
                            .label("Done")
                            .on_click(|_, w, cx| w.close_sheet(cx)),
                    )
            });
        })
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(_: &mut Window, cx: &mut App) -> Sheet
pub fn title(self, title: impl IntoElement + 'static) -> Sheet
pub fn footer(self, footer: impl IntoElement) -> Sheet
pub fn size(self, size: impl Into<DefiniteLength>) -> Sheet
pub fn resizable(self, resizable: bool) -> Sheet
pub fn overlay(self, overlay: bool) -> Sheet
pub fn overlay_closable(self, overlay_closable: bool) -> Sheet
```

## 事件 · Events

```text
pub fn on_close( self, on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Sheet
```
