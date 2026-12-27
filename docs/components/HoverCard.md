# HoverCard · 悬停卡片

`elegant_ui::component::HoverCard`

## 使用与默认行为 · Usage and defaults

Configure independent opening and closing delays. Keep important commands accessible by keyboard.

悬停在成员名上 250 毫秒，移入卡片即可切换关注状态。移出后延迟关闭。

[Gallery · hover_card](../../examples/gallery/general.rs#L200) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> HoverCard
pub fn anchor(self, anchor: impl Into<Anchor>) -> HoverCard
pub fn trigger<T>(self, trigger: T) -> HoverCardwhere T: IntoElement + 'static,
pub fn trigger_style(self, style: StyleRefinement) -> HoverCard
pub fn content<F, E>(self, content: F) -> HoverCardwhere F: Fn(&mut HoverCardState, &mut Window, &mut Context<'_, HoverCardState>) -> E + 'static, E: IntoElement + 'static,
pub fn open_delay(self, duration: Duration) -> HoverCard
pub fn close_delay(self, duration: Duration) -> HoverCard
pub fn appearance(self, appearance: bool) -> HoverCard
```

## 事件 · Events

```text
pub fn on_open_change<F>(self, callback: F) -> HoverCardwhere F: Fn(&bool, &mut Window, &mut App) + 'static,
```
