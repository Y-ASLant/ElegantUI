# Settings · 设置页

`elegant_ui::component::Settings`

## 使用与默认行为 · Usage and defaults

页面与查询由 SettingsState 保存。打开设置页，搜索设置、切换字段并查看分组。仅保留当前示例的状态。

Use SettingsState to hold pages, query and selection.

Search settings and update a switch or checkbox.

[Gallery · settings](../../gallery/src/integrations.rs#L278) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("settings", cx, SettingsState::new);
    let saved = w.use_keyed_state("save", cx, |_, _| true);
    let read = saved.clone();
    let toggle = SettingField::switch(
        move |cx| *read.read(cx),
        move |v, cx| {
            saved.update(cx, |current, cx| {
                *current = v;
                cx.notify();
            })
        },
    );
    let group = SettingGroup::new()
        .title("常规")
        .item(SettingItem::new("自动保存", toggle).id("auto"));
    div().w_full().h(px(230.)).child(
        Settings::new("page")
            .state(&state)
            .page(SettingPage::new("工作区").group(group))
            .with_size(ControlSize::Medium),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("settings", cx, SettingsState::new);
    let saved = w.use_keyed_state("save", cx, |_, _| true);
    let read = saved.clone();
    let toggle = SettingField::switch(
        move |cx| *read.read(cx),
        move |v, cx| {
            saved.update(cx, |current, cx| {
                *current = v;
                cx.notify();
            })
        },
    );
    let group = SettingGroup::new()
        .title("General")
        .item(SettingItem::new("Auto save", toggle).id("auto"));
    div().w_full().h(px(230.)).child(
        Settings::new("page")
            .state(&state)
            .page(SettingPage::new("Workspace").group(group))
            .with_size(ControlSize::Medium),
    )
}
```

</details>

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
