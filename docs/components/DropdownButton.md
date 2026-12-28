# DropdownButton · 下拉按钮

`elegant_ui::component::DropdownButton`

## 使用与默认行为 · Usage and defaults

Supply keyed items and on_change for a Fluent menu. For a Kit popup, provide dropdown_menu and optionally a primary button with its own action.

使用右侧箭头选择导出格式，点击左侧主操作预览结果。不会写入文件。

[Gallery · dropdown_button](../../examples/gallery/controls.rs#L173) · [API](../../API.md) · [Index](README.md)

Traits · `Sizable` · `Disableable` · `OnChange`

## 构造与属性 · Construction and properties

```text
pub fn button(self, button: GroupButton) -> Self
pub fn dropdown_menu( self, build: impl Fn(PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static, ) -> Self
pub fn dropdown_menu_with_anchor( self, anchor: impl Into<Anchor>, build: impl Fn(PopupMenu, &mut Window, &mut Context<'_, PopupMenu>) -> PopupMenu + 'static, ) -> Self
pub fn outline(self) -> Self
pub fn new(id: impl Into<ElementId>) -> Self
pub fn label(self, text: impl Into<SharedString>) -> Self
pub fn icon(self, icon: impl Into<SharedString>) -> Self
pub fn menu_accessibility_label(self, label: impl Into<SharedString>) -> Self
pub fn variant(self, tone: Tone) -> Self
pub fn item(self, item: MenuItem) -> Self
pub fn items(self, items: impl IntoIterator<Item = MenuItem>) -> Self
```

## 事件 · Events

```text
pub fn on_click( self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Self
pub fn on_change( self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static, ) -> Self
```
