# FileDropZone · 文件拖放区

`elegant_ui::component::FileDropZone`

## 使用与默认行为 · Usage and defaults

The callback receives local paths only. Browsing, reads, retries and uploads belong to the host.

拖入文件后仅显示名称。点击模拟传输进度，不读取或上传文件。

[Gallery · file_drop_zone](../../examples/gallery/suite.rs#L239) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, v: impl Into<SharedString>) -> Self
pub fn progress(self, v: f32) -> Self
pub fn error(self, v: impl Into<SharedString>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static, ) -> Self
```
