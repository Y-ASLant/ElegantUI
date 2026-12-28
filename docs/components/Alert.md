# Alert · 内联提示

`elegant_ui::component::Alert`

## 使用与默认行为 · Usage and defaults

Inline message with optional title and close action. The parent controls visibility.

关闭提示，再点击下一条切换提示类型。

[Gallery · alert](../../examples/gallery/essentials.rs#L277) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn with_variant(self, variant: AlertVariant) -> Self
pub fn info(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn warning(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn error(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn success(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self
pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self
pub fn title(self, value: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn banner(self, banner: bool) -> Self
pub fn visible(self, visible: bool) -> Self
```

## 事件 · Events

```text
pub fn on_close( self, close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
