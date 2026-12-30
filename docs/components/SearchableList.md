# SearchableList · 分组搜索列表

`elegant_ui::component::SearchableList`

## 使用与默认行为 · Usage and defaults

委托提供查询、分组和空结果。在分组列表输入关键词，使用方向键选择条目并按回车确认。

Provide a Kit delegate that can filter and group data.

Filter results across sections and confirm a choice.

[Gallery · searchable_list](../../examples/gallery/integrations.rs#L249) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

在普通 GPUI 视图中调用 `sample`。在同一页面复用时为每个实例提供不同的 ID。
Call `sample` in a GPUI view. Give sibling instances unique IDs.

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    struct Results(Vec<&'static str>);
    impl ListDelegate for Results {
        type Item = ListItem;
        fn items_count(&self, _: usize, _: &App) -> usize {
            self.0.len()
        }
        fn set_selected_index(
            &mut self,
            _: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) {
        }
        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) -> Option<ListItem> {
            let item = *self.0.get(ix.row)?;
            Some(ListItem::new(item, item))
        }
        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            cx: &mut Context<SearchableListState<Self>>,
        ) -> kit::Task<()> {
            self.0 = ["草稿", "项目", "已完成"]
                .into_iter()
                .filter(|s| s.contains(query))
                .collect();
            cx.notify();
            kit::Task::ready(())
        }
    }
    let state = w.use_keyed_state("results", cx, |w, cx| {
        SearchableListState::new(Results(vec!["草稿", "项目", "已完成"]), w, cx)
            .searchable(true)
    });
    div().h(px(148.)).w_full().child(
        SearchableList::new(&state)
            .search_placeholder("输入关键词")
            .with_size(ControlSize::Medium),
    )
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    struct Results(Vec<&'static str>);
    impl ListDelegate for Results {
        type Item = ListItem;
        fn items_count(&self, _: usize, _: &App) -> usize {
            self.0.len()
        }
        fn set_selected_index(
            &mut self,
            _: Option<IndexPath>,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) {
        }
        fn render_item(
            &mut self,
            ix: IndexPath,
            _: &mut Window,
            _: &mut Context<SearchableListState<Self>>,
        ) -> Option<ListItem> {
            let item = *self.0.get(ix.row)?;
            Some(ListItem::new(item, item))
        }
        fn perform_search(
            &mut self,
            query: &str,
            _: &mut Window,
            cx: &mut Context<SearchableListState<Self>>,
        ) -> kit::Task<()> {
            self.0 = ["Draft", "Project", "Complete"]
                .into_iter()
                .filter(|s| s.contains(query))
                .collect();
            cx.notify();
            kit::Task::ready(())
        }
    }
    let state = w.use_keyed_state("results", cx, |w, cx| {
        SearchableListState::new(Results(vec!["Draft", "Project", "Complete"]), w, cx)
            .searchable(true)
    });
    div().h(px(148.)).w_full().child(
        SearchableList::new(&state)
            .search_placeholder("Enter keywords")
            .with_size(ControlSize::Medium),
    )
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(state: &Entity<ListState<D>>) -> List<D>
pub fn scrollbar_visible(self, visible: bool) -> List<D>
pub fn scroll_bounce(self, enabled: bool) -> List<D>
pub fn search_placeholder(self, placeholder: impl Into<SharedString>) -> List<D>
```
