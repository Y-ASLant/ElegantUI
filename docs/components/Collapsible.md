# Collapsible · 独立折叠区

`elegant_ui::component::Collapsible`

## 使用与默认行为 · Usage and defaults

Initially closed. A single boolean controls expansion.

点击标题或按 Enter 展开与收起，快速反向操作时平滑过渡。

[Gallery · collapsible](../../examples/gallery/integrations.rs#L72) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn motion_id(self, id: impl Into<ElementId>) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn open(self, open: bool) -> Self
pub fn content(self, body: impl IntoElement) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&bool, &mut Window, &mut App) + 'static, ) -> Self
```
