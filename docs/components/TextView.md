# TextView · 富文本

`elegant_ui::component::TextView`

## 使用与默认行为 · Usage and defaults

Choose static Markdown or HTML, or hold a state entity for changing content.

切换 Markdown 与 HTML 内容。在预览中选中并复制文字。

[Gallery · text_view](../../examples/gallery/advanced.rs#L432) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<TextViewState>) -> Self
pub fn markdown( id: impl Into<ElementId>, source: impl Into<SharedString>, ) -> Self
pub fn html(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self
pub fn selectable(self, value: bool) -> Self
pub fn scrollable(self, value: bool) -> Self
pub fn stream_fade(self, value: bool) -> Self
```

## 事件 · Events

```text
pub fn on_link_click( self, f: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_task_toggle( self, f: impl Fn(&TaskToggleEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
