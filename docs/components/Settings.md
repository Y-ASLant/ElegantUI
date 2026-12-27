# Settings · 设置页

`elegant_ui::component::Settings`

## 使用与默认行为 · Usage and defaults

Use SettingsState to hold pages, query and selection.

打开设置页，搜索设置、切换字段并查看分组。仅保留当前示例的状态。

[Gallery · settings](../../examples/gallery/integrations.rs#L273) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> Settings
pub fn searchable(self, searchable: bool) -> Settings
pub fn sidebar_width(self, width: impl Into<Pixels>) -> Settings
pub fn sidebar_size_range(self, range: impl Into<Range<Pixels>>) -> Settings
pub fn page(self, page: SettingPage) -> Settings
pub fn pages(self, pages: impl IntoIterator<Item = SettingPage>) -> Settings
pub fn section(self, section: SettingSection) -> Settings
pub fn with_group_variant(self, variant: GroupBoxVariant) -> Settings
pub fn sidebar_style(self, style: &StyleRefinement) -> Settings
pub fn default_selected_index(self, index: SelectIndex) -> Settings
pub fn header_style(self, style: &StyleRefinement) -> Settings
pub fn state(self, state: &Entity<SettingsState>) -> Settings
```
