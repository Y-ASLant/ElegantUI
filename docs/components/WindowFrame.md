# WindowFrame · 窗口标题栏

`elegant_ui::component::WindowFrame`

## 使用与默认行为 · Usage and defaults

默认卡片式，标题栏与侧栏可单独覆盖。打开独立窗口预览三种 Fluent 样式，拖动标题栏或使用系统窗口按钮。

Choose Card (default), Separated or Integrated. Use WindowChrome for per-window overrides. The host owns persistence and platform window options.

Open a separate window to try the window presets.

[Gallery · caption](../../examples/gallery/patterns.rs#L386) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: WindowFrame| item;
    Button::new("workspace")
        .label("新建窗口")
        .on_click(move |_, _, cx| {
            let frame = configure.clone();
            struct Workspace<F>(F);
            impl<F: Fn(WindowFrame) -> WindowFrame + 'static> Render for Workspace<F> {
                fn render(
                    &mut self,
                    _: &mut Window,
                    _: &mut Context<Self>,
                ) -> impl IntoElement {
                    (self.0)(
                        WindowFrame::new("workspace")
                            .title_bar("工作区")
                            .content("文档"),
                    )
                }
            }
            kit::open_window(
                kit::component::TitleBar::window_options(),
                cx,
                move |_, cx| cx.new(|_| Workspace(frame)),
            )
            .detach_and_log_err(cx);
        })
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    let configure = |item: WindowFrame| item;
    Button::new("workspace")
        .label("New window")
        .on_click(move |_, _, cx| {
            let frame = configure.clone();
            struct Workspace<F>(F);
            impl<F: Fn(WindowFrame) -> WindowFrame + 'static> Render for Workspace<F> {
                fn render(
                    &mut self,
                    _: &mut Window,
                    _: &mut Context<Self>,
                ) -> impl IntoElement {
                    (self.0)(
                        WindowFrame::new("workspace")
                            .title_bar("Workspace")
                            .content("Documents"),
                    )
                }
            }
            kit::open_window(
                kit::component::TitleBar::window_options(),
                cx,
                move |_, cx| cx.new(|_| Workspace(frame)),
            )
            .detach_and_log_err(cx);
        })
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn chrome(self, chrome: impl Into<WindowChrome>) -> Self
pub fn title_bar(self, title: impl IntoElement) -> Self
pub fn title_bar_actions(self, actions: impl IntoElement) -> Self
pub fn sidebar(self, sidebar: impl IntoElement) -> Self
pub fn content(self, content: impl IntoElement) -> Self
pub fn show_maximize(self, show: bool) -> Self
```
