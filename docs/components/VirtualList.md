# VirtualList · 虚拟列表

`elegant_ui::component::VirtualList`

## 使用与默认行为 · Usage and defaults

Supply row sizes and render only the requested index range.

滚动浏览一万行不同高度的记录。可直接跳到开头或末尾，点击行选中。

[Gallery · virtual_list](../../examples/gallery/controls.rs#L448) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new<V: Render, R: IntoElement>( id: impl Into<ElementId>, owner: Entity<V>, sizes: Rc<Vec<Size<Pixels>>>, render: impl Fn(&mut V, usize, &mut Window, &mut Context<'_, V>) -> R + 'static, ) -> Self
pub fn track_scroll(self, handle: &VirtualListScrollHandle) -> Self
```
