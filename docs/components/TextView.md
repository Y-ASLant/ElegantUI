# TextView · 富文本

`elegant_ui::component::TextView`

## 使用与默认行为 · Usage and defaults

静态源或持久实体提供文档，无编辑行为。切换 Markdown 与 HTML 内容。在预览中选中并复制文字。

Choose static Markdown or HTML, or retain a state entity. Use plugins for custom Markdown blocks and builders for table and code actions. Call measure(width, window, cx) during render or prepaint. It parses synchronously and uses the same typography as rendering.

Switch between Markdown and HTML and inspect text selection.

[Gallery · text_view](../../examples/gallery/advanced.rs#L464) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    TextView::markdown("help", "**文档**\n\n按 Esc 关闭。")
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    TextView::markdown("help", "**Document**\n\nPress Esc to close.")
}
```

</details>

## 构造与属性 · Construction and properties

```text
pub fn image_source( self, resolver: impl Fn(&SharedUri) -> ImageSource + Send + Sync + 'static, ) -> Self
pub fn style(self, style: TextViewStyle) -> Self
pub fn list_style(self, style: StyleRefinement) -> Self
pub fn blockquote_style(self, style: StyleRefinement) -> Self
pub fn selection_format(self, format: SelectionFormat) -> Self
pub fn max_lines(self, count: usize) -> Self
pub fn link( self, resolve: impl Fn(&Link, &App) -> Option<Link> + Send + Sync + 'static, ) -> Self
pub fn link_tooltip( self, build: impl Fn(&SharedString, &mut Window, &mut App) -> AnyView + Send + Sync + 'static, ) -> Self
pub fn markdown_extensions(self, value: MarkdownExtensions) -> Self
pub fn markdown_block_parser( self, parser: impl for<'a> Fn(&Node, &MarkdownParseContext<'a>) -> Option<MarkdownNode> + Send + Sync + 'static, ) -> Self
pub fn motion(self, motion: TextViewMotion) -> Self
pub fn plugin(self, plugin: impl TextViewPlugin) -> Self
pub fn inline_code_style(self, style: StyleRefinement) -> Self
pub fn markdown_mdx(self) -> Self
pub fn code_block_actions<E: IntoElement>( self, draw: impl Fn(&CodeBlock, &mut Window, &mut App) -> E + Send + Sync + 'static, ) -> Self
pub fn table_actions<E: IntoElement>( self, draw: impl Fn(&TableData, &mut Window, &mut App) -> E + Send + Sync + 'static, ) -> Self
pub fn markdown_block_renderer<E: IntoElement>( self, name: impl Into<SharedString>, draw: impl Fn(&MarkdownNode, &mut Window, &mut App) -> E + Send + Sync + 'static, ) -> Self
pub fn new(state: &Entity<TextViewState>) -> Self
pub fn markdown( id: impl Into<ElementId>, source: impl Into<SharedString>, ) -> Self
pub fn html(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self
pub fn selectable(self, value: bool) -> Self
pub fn scrollable(self, value: bool) -> Self
pub fn stream_fade(self, value: bool) -> Self
pub fn measure( &self, width: Pixels, window: &mut Window, cx: &mut App, ) -> Result<Size<Pixels>, SharedString>
```

## 事件 · Events

```text
pub fn on_link_hover( self, f: impl Fn(Option<&SharedString>, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_reveal( self, f: impl Fn(Bounds<Pixels>, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_link_click( self, f: impl Fn(&SharedString, &ClickEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
pub fn on_task_toggle( self, f: impl Fn(&TaskToggleEvent, &mut Window, &mut App) + Send + Sync + 'static, ) -> Self
```
