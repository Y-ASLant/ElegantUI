# Pagination · 分页

`elegant_ui::component::Pagination`

## 使用与默认行为 · Usage and defaults

Apply requested page changes in the host. Compact mode shows only previous and next controls.

切换页码，点击省略号跳过一组页码。到达边界时禁用相应箭头。

[Gallery · pagination](../../examples/gallery/controls.rs#L149) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn current_page(self, page: usize) -> Self
pub fn total_pages(self, total: usize) -> Self
pub fn compact(self) -> Self
pub fn new(id: impl Into<ElementId>, page: usize, total: usize) -> Self
pub fn visible_pages(self, count: usize) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&usize, &mut Window, &mut App) + 'static, ) -> Self
```
