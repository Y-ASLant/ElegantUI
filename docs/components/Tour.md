# Tour · 分步引导

`elegant_ui::component::Tour`

## 使用与默认行为 · Usage and defaults

步骤索引由宿主提供，None 表示关闭。点击开始引导，左右方向键切换步骤，Esc 退出。

Keep step anchors in the view model. None closes the tour. Arrow keys navigate and Escape closes.

Follow the highlighted steps or dismiss the tour.

[Gallery · tour](../../examples/gallery/suite.rs#L333) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("step", cx, |_, _| Option::<usize>::None);
    let stops = w
        .use_keyed_state("targets", cx, |_, _| {
            [
                TourStep::new("第一步", "新建项目"),
                TourStep::new("第二步", "添加收藏"),
            ]
        })
        .read(cx)
        .clone();
    let step = *state.read(cx);
    let start = state.clone();
    div()
        .flex()
        .gap_3()
        .items_center()
        .child(stops[0].target("新建"))
        .child(
            Button::new("begin")
                .label("引导")
                .with_size(ControlSize::Medium)
                .disabled(false)
                .on_click(move |_, w, cx| {
                    start.update(cx, |s, _| *s = Some(0));
                    w.refresh();
                }),
        )
        .child(stops[1].target("收藏"))
        .child(
            Tour::new("tour")
                .items(stops)
                .current(step)
                .with_size(ControlSize::Medium)
                .disabled(false)
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("step", cx, |_, _| Option::<usize>::None);
    let stops = w
        .use_keyed_state("targets", cx, |_, _| {
            [
                TourStep::new("Step 1", "New project"),
                TourStep::new("Step 2", "Add favorite"),
            ]
        })
        .read(cx)
        .clone();
    let step = *state.read(cx);
    let start = state.clone();
    div()
        .flex()
        .gap_3()
        .items_center()
        .child(stops[0].target("New"))
        .child(
            Button::new("begin")
                .label("Tour")
                .with_size(ControlSize::Medium)
                .disabled(false)
                .on_click(move |_, w, cx| {
                    start.update(cx, |s, _| *s = Some(0));
                    w.refresh();
                }),
        )
        .child(stops[1].target("Favorite"))
        .child(
            Tour::new("tour")
                .items(stops)
                .current(step)
                .with_size(ControlSize::Medium)
                .disabled(false)
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
}
```

</details>

Traits · `Sizable` · `Disableable` · `OnChange` · `WriteValue`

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
