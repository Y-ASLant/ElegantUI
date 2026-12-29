# LiveRegion · 动态播报

`elegant_ui::component::LiveRegion`

## 使用与默认行为 · Usage and defaults

Publish concise changes to assistive technology without moving focus.

点击新增提醒。内容变化会通过无障碍树通知屏幕阅读器，不转移焦点。

[Gallery · live_region](../../examples/gallery/general.rs#L265) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new( id: impl Into<ElementId>, text: impl Into<SharedString>, ) -> LiveRegion
pub fn assertive(self) -> LiveRegion
```
