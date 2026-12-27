# SettingCard · 设置卡片

`elegant_ui::component::SettingCard`

## 使用与默认行为 · Usage and defaults

A title is required. Description, error, controls and body are optional slots.

将标题、说明和控件组合成一行，窄屏下自动换行。

[Gallery · setting](../../examples/gallery/samples.rs#L2000) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<SharedString>, title: impl IntoElement) -> Self
pub fn icon(self, name: &str) -> Self
pub fn description(self, element: impl IntoElement) -> Self
pub fn error(self, element: impl IntoElement) -> Self
pub fn control(self, element: impl IntoElement) -> Self
pub fn body(self, element: impl IntoElement) -> Self
```
