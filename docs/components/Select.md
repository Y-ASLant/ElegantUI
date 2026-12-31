# Select · 下拉选择

`elegant_ui::component::Select`

## 使用与默认行为 · Usage and defaults

默认无选中值，空集合或全禁用时不可展开，自定义空视图除外。打开列表，用方向键移动、Enter 确认或 Esc 取消。

The host commits stable keys. Set search_placeholder to filter by key or label. Empty lists are disabled unless an empty builder is supplied. The clear button needs on_clear. Use variable_item_height(true) for multiline options. The default virtual list uses one uniform row height.

Choose a format using the pointer or arrow keys. Escape cancels.

[Gallery · select](../../gallery/src/samples.rs#L1903) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("format-value", cx, |_, _| Some(SharedString::from("jpeg")));
    field(state, cx)
}

/// Reuse this picker with an entity owned by the surrounding form.
pub fn field(state: Entity<Option<SharedString>>, cx: &App) -> Select {
    let selected = state.read(cx).clone();
    Select::new("format")
        .label("导出格式")
        .placeholder("请选择格式")
        .when_some(selected, |c, key| c.selected(key))
        .item("png", "PNG 图像")
        .item("jpeg", "JPEG 图像")
        .item("svg", "SVG 矢量图")
        .item("pdf", "PDF 文档")
        .variable_item_height(false)
        .cleanable(false)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |key, w, cx| {
            state.update(cx, |value, _| *value = Some(key.clone()));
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
    let state = w.use_keyed_state("format-value", cx, |_, _| Some(SharedString::from("jpeg")));
    field(state, cx)
}

/// Reuse this picker with an entity owned by the surrounding form.
pub fn field(state: Entity<Option<SharedString>>, cx: &App) -> Select {
    let selected = state.read(cx).clone();
    Select::new("format")
        .label("Export format")
        .placeholder("Choose a format")
        .when_some(selected, |c, key| c.selected(key))
        .item("png", "PNG image")
        .item("jpeg", "JPEG image")
        .item("svg", "SVG vector")
        .item("pdf", "PDF document")
        .variable_item_height(false)
        .cleanable(false)
        .with_size(ControlSize::Medium)
        .disabled(false)
        .on_change(move |key, w, cx| {
            state.update(cx, |value, _| *value = Some(key.clone()));
            w.refresh();
        })
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `BindValue` · `WriteValue`

## 构造与属性 · Construction and properties

```text
pub fn id(self, id: impl Into<ElementId>) -> Self
pub fn accessibility_label(self, text: impl Into<SharedString>) -> Self
pub fn appearance(self, visible: bool) -> Self
pub fn cleanable(self, enabled: bool) -> Self
pub fn search_placeholder(self, text: impl Into<SharedString>) -> Self
pub fn highlight_matches(self, enabled: bool) -> Self
pub fn variable_item_height(self, variable: bool) -> Self
pub fn scroll_bounce(self, enabled: bool) -> Self
pub fn empty<E: IntoElement + 'static>( self, build: impl Fn(&mut Window, &App) -> E + 'static, ) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item( self, key: impl Into<SharedString>, label: impl Into<SharedString>, ) -> Self
pub fn item_disabled( self, key: impl Into<SharedString>, label: impl Into<SharedString>, disabled: bool, ) -> Self
pub fn items( self, items: impl IntoIterator<Item = impl Into<SharedString>>, ) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn placeholder(self, label: impl Into<SharedString>) -> Self
pub fn selected(self, key: impl Into<SharedString>) -> Self
pub fn compact(self, compact: bool) -> Self
pub fn menu_width(self, width: Pixels) -> Self
pub fn menu_max_h(self, max_height: Pixels) -> Self
pub fn accessibility_id(self, id: impl Into<SharedString>) -> Self
pub fn title_prefix(self, prefix: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_clear( self, callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_open_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, change: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
