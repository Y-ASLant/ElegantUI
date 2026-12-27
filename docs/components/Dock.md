# Dock · 停靠面板

`elegant_ui::component::Dock`

## 使用与默认行为 · Usage and defaults

Create the dock state once. Layout serialization and restoring panel types are host responsibilities.

打开工作区，拖动页签到边缘拆分面板，或移入另一个标签组。点击还原可重置布局。

[Gallery · dock](../../examples/gallery/advanced.rs#L129) · [API](../../API.md) · [Index](README.md)

Traits · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn tabs( panes: impl IntoIterator<Item = Entity<DockPane>>, cx: &App, ) -> DockLayout
pub fn state( id: impl Into<SharedString>, layout: DockLayout, w: &mut Window, cx: &mut App, ) -> Entity<DockState>
pub fn new(state: &Entity<DockState>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&DockEvent, &mut Window, &mut App) + 'static, ) -> Self
```
