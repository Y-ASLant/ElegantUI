# Tag · 标签

`elegant_ui::component::Tag`

## 使用与默认行为 · Usage and defaults

Stable ID and optional removal action. Handle removal in the parent collection.

点击标签上的关闭按钮移除标签。点击还原恢复所有标签。

[Gallery · tag](../../examples/gallery/essentials.rs#L404) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, label: impl Into<SharedString>) -> Self
pub fn variant(self, status: Status) -> Self
pub fn color(self, color: impl Into<Hsla>) -> Self
pub fn outline(self) -> Self
pub fn rounded(self, radius: Pixels) -> Self
pub fn rounded_full(self) -> Self
```

## 事件 · Events

```text
pub fn on_remove( self, remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
```
