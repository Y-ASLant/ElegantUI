# SettingCard · 设置卡片

`elegant_ui::component::SettingCard`

## 使用与默认行为 · Usage and defaults

标题必填，描述、错误、操作和展开内容按需提供。将标题、说明和控件组合成一行，窄屏下自动换行。

A title is required. Description, error, controls and body are optional slots.

Toggle a preference with an icon, title and description.

[Gallery · setting](../../gallery/src/samples.rs#L2099) · [API](../../API.md) · [Index](README.md)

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

<details>
<summary>English example</summary>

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
    let state = w.use_keyed_state("sync", cx, |_, _| true);
    let enabled = *state.read(cx);
    SettingCard::new("autosave", "Auto sync")
        .icon("RefreshIcon")
        .description("Sync settings on save")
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

</details>

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<SharedString>, title: impl IntoElement) -> Self
pub fn icon(self, name: &str) -> Self
pub fn description(self, element: impl IntoElement) -> Self
pub fn error(self, element: impl IntoElement) -> Self
pub fn control(self, element: impl IntoElement) -> Self
pub fn body(self, element: impl IntoElement) -> Self
```
