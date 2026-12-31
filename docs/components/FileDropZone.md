# FileDropZone · 文件拖放区

`elegant_ui::component::FileDropZone`

## 使用与默认行为 · Usage and defaults

等待路径或选择请求，文件读取及上传由宿主完成。拖入文件后仅显示名称。点击模拟传输进度，不读取或上传文件。

The callback receives local paths only. Browsing, reads, retries and uploads belong to the host.

Drop files into the zone and inspect the selection.

[Gallery · file_drop_zone](../../gallery/src/suite.rs#L246) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("files", cx, |_, _| 0usize);
    let count = *state.read(cx);
    let simulate = state.clone();
    let label = if count == 0 {
        "拖入文件或点击模拟添加".to_owned()
    } else {
        format!("已选择 {count} 项，点击清空")
    };
    FileDropZone::new("drop")
        .label(label)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(move |_, w, cx| {
            simulate.update(cx, |s, _| *s = usize::from(*s == 0));
            w.refresh();
        })
        .on_change(move |paths, w, cx| {
            state.update(cx, |s, _| *s = paths.len());
            w.refresh();
        })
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
    let state = w.use_keyed_state("files", cx, |_, _| 0usize);
    let count = *state.read(cx);
    let simulate = state.clone();
    let label = if count == 0 {
        "Drop files or click to simulate".to_owned()
    } else {
        format!("{count} selected. Click to clear.")
    };
    FileDropZone::new("drop")
        .label(label)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_click(move |_, w, cx| {
            simulate.update(cx, |s, _| *s = usize::from(*s == 0));
            w.refresh();
        })
        .on_change(move |paths, w, cx| {
            state.update(cx, |s, _| *s = paths.len());
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, v: impl Into<SharedString>) -> Self
pub fn progress(self, v: f32) -> Self
pub fn error(self, v: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static, ) -> Self
```
