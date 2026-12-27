# FontChooser · 字体选择器

`elegant_ui::component::FontChooser`

## 使用与默认行为 · Usage and defaults

The default constructor previews fonts. The role-aware constructor filters incompatible faces.

打开本机已安装字体列表，用输入框筛选后点击预览。

[Gallery · fonts](../../examples/gallery/dialogs.rs#L44) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new(w: &mut Window, cx: &mut Context<'_, Self>) -> Self
pub fn for_role( role: FontRole, w: &mut Window, cx: &mut Context<'_, Self>, ) -> Self
pub fn selected(&self) -> &str
```
