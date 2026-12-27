# Tooltip · 自定义提示

`elegant_ui::component::Tooltip`

## 使用与默认行为 · Usage and defaults

Attach to a trigger and keep keyboard equivalents available without hover.

悬停查看带图标的提示内容，点击切换提示文字。

[Gallery · rich_tooltip](../../examples/gallery/integrations.rs#L592) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(text: impl Into<Text>) -> Tooltip
pub fn element<E, F>(builder: F) -> Tooltipwhere E: IntoElement, F: Fn(&mut Window, &mut App) -> E + 'static,
pub fn action( self, action: &(dyn Action + 'static), context: Option<&str>, ) -> Tooltip
pub fn key_binding(self, key_binding: Option<Kbd>) -> Tooltip
pub fn build(self, _: &mut Window, cx: &mut App) -> AnyView
```
