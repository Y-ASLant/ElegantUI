# DescriptionList · 属性列表

`elegant_ui::component::DescriptionList`

## 使用与默认行为 · Usage and defaults

按字段与值成对展示。点击切换横排和竖排，比较标签与值在窄区域内的布局。

Pair field labels with values. The host controls width and wrapping.

Switch between horizontal and vertical field labels.

[Gallery · description_list](../../examples/gallery/general.rs#L154) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    DescriptionList::new()
        .bordered(true)
        .item("文件名", "月报", 1)
        .item("状态", "已归档", 1)
        .with_size(ControlSize::Medium)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(_w: &mut Window, _cx: &mut Context<V>) -> impl IntoElement {
    DescriptionList::new()
        .bordered(true)
        .item("File name", "Monthly report", 1)
        .item("Status", "Archived", 1)
        .with_size(ControlSize::Medium)
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new() -> DescriptionList
pub fn vertical() -> DescriptionList
pub fn horizontal() -> DescriptionList
pub fn label_width( self, label_width: impl Into<DefiniteLength>, ) -> DescriptionList
pub fn layout(self, layout: Axis) -> DescriptionList
pub fn bordered(self, bordered: bool) -> DescriptionList
pub fn columns(self, columns: usize) -> DescriptionList
pub fn item( self, label: impl Into<DescriptionText>, value: impl Into<DescriptionText>, span: usize, ) -> DescriptionList
pub fn child(self, child: impl Into<DescriptionItem>) -> DescriptionList
pub fn children( self, children: impl IntoIterator<Item = impl Into<DescriptionItem>>, ) -> DescriptionList
pub fn separator(self) -> DescriptionList
```
