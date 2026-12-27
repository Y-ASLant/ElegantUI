# SearchableList · 分组搜索列表

`elegant_ui::component::SearchableList`

## 使用与默认行为 · Usage and defaults

Provide a Kit delegate that can filter and group data.

在分组列表输入关键词，使用方向键选择条目并按回车确认。

[Gallery · searchable_list](../../examples/gallery/integrations.rs#L244) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<ListState<D>>) -> List<D>
pub fn scrollbar_visible(self, visible: bool) -> List<D>
pub fn scroll_bounce(self, enabled: bool) -> List<D>
pub fn search_placeholder(self, placeholder: impl Into<SharedString>) -> List<D>
```
