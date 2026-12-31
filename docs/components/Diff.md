# Diff · 代码差异

`elegant_ui::component::Diff`

## 使用与默认行为 · Usage and defaults

从 DiffState 读取补丁，只读展示。对照修改前后的文本，切换统一视图与左右分栏，点击行号选择代码。

Read-only patch comparison with optional sticky headers, line annotations and gutter markers. Text click handlers return whether they consumed the event.

Review added and removed lines in a patch.

[Gallery · diff](../../gallery/src/advanced.rs#L235) · [API](../../API.md) · [Index](README.md)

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
    let state = w.use_keyed_state("diff", cx, |_, cx| {
        let patch = "--- a/file.txt\n+++ b/file.txt\n@@ -1 +1 @@\n-old\n+new\n";
        DiffState::new(DiffFile::parse(patch).expect("valid patch"), cx)
    });
    div()
        .w_full()
        .h(px(164.))
        .child(Diff::new(&state).line_number(true))
}
```

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn syntax_highlight(self, enabled: bool) -> Self
pub fn sticky_header(self, enabled: bool) -> Self
pub fn hover_highlight(self, highlight: DiffHoverHighlight) -> Self
pub fn hunk_separator(self, separator: DiffHunkSeparator) -> Self
pub fn change_indicator(self, indicator: DiffChangeIndicator) -> Self
pub fn change_background(self, enabled: bool) -> Self
pub fn horizontal_scrollbar_mode(self, mode: ScrollbarMode) -> Self
pub fn annotations( self, items: impl IntoIterator<Item = DiffAnnotation>, ) -> Self
pub fn decorations( self, items: impl IntoIterator<Item = DiffDecoration>, ) -> Self
pub fn span_highlights( self, items: impl IntoIterator<Item = DiffSpanHighlight>, ) -> Self
pub fn gutter_markers( self, items: impl IntoIterator<Item = DiffGutterMarker>, ) -> Self
pub fn text_cursor(self, cursor: CursorStyle) -> Self
pub fn notice<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> Option<E> + 'static, ) -> Self
pub fn new(state: &Entity<DiffState>) -> Self
pub fn header_visible(self, value: bool) -> Self
pub fn line_number(self, value: bool) -> Self
pub fn soft_wrap(self, value: bool) -> Self
pub fn split_ratio(self, value: f32) -> Self
pub fn render_annotation<E: IntoElement>( self, draw: impl Fn(&DiffAnnotation, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn annotation_content<E: IntoElement>( self, draw: impl Fn(&DiffAnnotation, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn render_gutter_marker<E: IntoElement>( self, draw: impl Fn(&DiffGutterMarker, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn render_header<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn render_header_prefix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn render_header_title_suffix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn render_header_suffix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn header<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn header_prefix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn header_title_suffix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
pub fn header_suffix<E: IntoElement>( self, draw: impl Fn(&DiffFile, &mut Window, &mut App) -> E + 'static, ) -> Self
```

## 事件 · Events

```text
pub fn on_add_annotation( self, handler: impl Fn(&DiffLineRange, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_line_hover( self, handler: impl Fn(Option<&DiffLinePosition>, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_text_hover( self, handler: impl Fn(Option<&DiffTextPosition>, Modifiers, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_text_click( self, handler: impl Fn(&DiffTextPosition, &ClickEvent, &mut Window, &mut App) -> bool + 'static, ) -> Self
pub fn on_line_click( self, f: impl Fn(&DiffLinePosition, &ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&DiffEvent, &mut Window, &mut App) + 'static, ) -> Self
```
