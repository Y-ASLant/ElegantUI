# ListItem · 可搜索列表

`elegant_ui::component::ListItem`

## 使用与默认行为 · Usage and defaults

Give each row a stable key independent of its label. Rows are enabled by default and can include an icon and secondary text.

搜索项目名称或类型，点击或按回车确认选中项。禁用项不可选择。

[Gallery · list_view](../../examples/gallery/controls.rs#L423) · [API](../../API.md) · [Index](README.md)

Traits · `Disableable`

## 构造与属性 · Construction and properties

```text
pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self
pub fn icon(self, name: impl Into<SharedString>) -> Self
pub fn detail(self, text: impl Into<SharedString>) -> Self
pub fn disabled(self, value: bool) -> Self
pub fn key(&self) -> &SharedString
pub fn label(&self) -> &SharedString
```
