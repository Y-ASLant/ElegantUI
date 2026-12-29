# SettingCard · 设置卡片

`elegant_ui::component::SettingCard`

## 使用与默认行为 · Usage and defaults

A title is required. Description, error, controls and body are optional slots.

将标题、说明和控件组合成一行，窄屏下自动换行。

[Gallery · setting](../../examples/gallery/samples.rs#L2088) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("sync", cx, |_, _| true);
    let enabled = *state.read(cx);
    SettingCard::new("autosave", "自动同步")
        .icon("RefreshIcon")
        .description("保存时同步设置")
        .control(
            Switch::new("enabled")
                .checked(enabled)
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
}
```

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<SharedString>, title: impl IntoElement) -> Self
pub fn icon(self, name: &str) -> Self
pub fn description(self, element: impl IntoElement) -> Self
pub fn error(self, element: impl IntoElement) -> Self
pub fn control(self, element: impl IntoElement) -> Self
pub fn body(self, element: impl IntoElement) -> Self
```
