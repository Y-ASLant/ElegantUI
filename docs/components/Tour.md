# Tour · 分步引导

`elegant_ui::component::Tour`

## 使用与默认行为 · Usage and defaults

Keep step anchors in the view model. None closes the tour. Arrow keys navigate and Escape closes.

点击开始引导，左右方向键切换步骤，Esc 退出。

[Gallery · tour](../../examples/gallery/suite.rs#L326) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn item(self, step: TourStep) -> Self
pub fn items(self, steps: impl IntoIterator<Item = TourStep>) -> Self
pub fn current(self, index: Option<usize>) -> Self
```

## 事件 · Events

```text
pub fn on_change( self, f: impl Fn(&Option<usize>, &mut Window, &mut App) + 'static, ) -> Self
```
