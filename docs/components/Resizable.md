# Resizable · 可调面板

`elegant_ui::component::Resizable`

## 使用与默认行为 · Usage and defaults

Keep panel state and size constraints in the host. Persist sizes only when needed.

拖动中间分隔线调整两侧宽度。点击还原重置左侧宽度。

[Gallery · resizable](../../examples/gallery/controls.rs#L365) · [API](../../API.md) · [Index](README.md)

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn vertical(self) -> Self
pub fn with_state(self, state: &Entity<ResizableState>) -> Self
pub fn child(self, panel: ResizablePanel) -> Self
pub fn panel(self, content: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_resize( self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[Pixels], &mut Window, &mut App) + 'static, ) -> Self
```
