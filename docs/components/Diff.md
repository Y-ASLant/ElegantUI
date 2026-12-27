# Diff · 代码差异

`elegant_ui::component::Diff`

## 使用与默认行为 · Usage and defaults

Read-only comparison of parsed patches. Switching display mode does not write files.

对照修改前后的文本，切换统一视图与左右分栏，点击行号选择代码。

[Gallery · diff](../../examples/gallery/advanced.rs#L226) · [API](../../API.md) · [Index](README.md)

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<DiffState>) -> Self
pub fn header_visible(self, value: bool) -> Self
pub fn line_number(self, value: bool) -> Self
pub fn soft_wrap(self, value: bool) -> Self
pub fn split_ratio(self, value: f32) -> Self
```

## 事件 · Events

```text
pub fn on_line_click( self, f: impl Fn(&DiffLinePosition, &ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&DiffEvent, &mut Window, &mut App) + 'static, ) -> Self
```
