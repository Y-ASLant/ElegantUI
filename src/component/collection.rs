//! Selectable lists, hierarchical trees and variable-height viewport rendering.
use super::*;
use crate::design;
use crate::i18n::labels;
use crate::theme;
pub use base::{TreeEntry, TreeEvent, TreeItem, TreeState, VirtualListScrollHandle};
use gpui_kit::component::{IndexPath, Selectable, list as kit_list};
pub use kit_list::ListEvent;
use std::{panic::AssertUnwindSafe, sync::Arc};

// TreeState's selection_events signal only the multiple-selection path.
// Observe the lead key for both widgets, independent of cursor motion and rerenders.
struct SelectionWatch {
    key: Option<SharedString>,
    callback: std::cell::RefCell<Option<Callback<SharedString>>>,
    _subscription: Subscription,
}
fn watch_selection<T: 'static>(
    state: &Entity<T>,
    current: fn(&T) -> Option<SharedString>,
    change: Option<Callback<SharedString>>,
    w: &mut Window,
    cx: &mut App,
) {
    if change.is_none() {
        return;
    }
    let watch = w.use_keyed_state(
        (ElementId::View(state.entity_id()), "selected-key"),
        cx,
        |w, cx: &mut Context<SelectionWatch>| {
            let key = current(state.read(cx));
            let subscription = cx.observe_in(state, w, move |watch, source, w, cx| {
                let next = current(source.read(cx));
                if watch.key == next {
                    return;
                }
                watch.key = next;
                let callback = watch.callback.borrow().clone();
                if let (Some(f), Some(key)) = (callback, watch.key.as_ref()) {
                    f(key, w, cx);
                }
            });
            SelectionWatch {
                key,
                callback: Default::default(),
                _subscription: subscription,
            }
        },
    );
    *watch.read(cx).callback.borrow_mut() = change;
}

// Only store an immutable callback handle on the data model. GPUI listeners
// may hold a WeakEntity. Invoking one still requires a live Window and App.
type RowOptions =
    Arc<dyn Fn(kit_list::ListItem) -> kit_list::ListItem + Send + Sync + std::panic::RefUnwindSafe>;

#[derive(Clone, IntoElement)]
pub struct ListItem {
    rich: Option<RowOptions>,
    accessible: Option<SharedString>,
    separator: bool,
    key: SharedString,
    label: SharedString,
    icon: Option<SharedString>,
    detail: Option<SharedString>,
    selected: bool,
    pub(super) disabled: bool,
    size: ControlSize,
}
impl ListItem {
    fn refine(
        mut self,
        edit: impl Fn(kit_list::ListItem) -> kit_list::ListItem + Send + Sync + 'static,
    ) -> Self {
        let prior = self.rich.take();
        let edit = AssertUnwindSafe(edit);
        self.rich = Some(Arc::new(move |row| {
            edit(match &prior {
                Some(f) => f(row),
                None => row,
            })
        }));
        self
    }
    pub fn selected(self, value: bool) -> Self {
        Selectable::selected(self, value)
    }
    pub fn confirmed(self, value: bool) -> Self {
        self.refine(move |r| r.confirmed(value))
    }
    pub fn separator(mut self) -> Self {
        self.separator = true;
        self.disabled = true;
        self
    }
    pub fn accessibility_label(mut self, text: impl Into<SharedString>) -> Self {
        self.accessible = Some(text.into());
        self
    }
    pub fn check_icon(self, icon: impl Into<gpui_kit::component::Icon>) -> Self {
        let icon = icon.into();
        self.refine(move |r| r.check_icon(icon.clone()))
    }
    pub fn suffix<E: IntoElement>(
        self,
        build: impl Fn(&mut Window, &mut App) -> E + Send + Sync + 'static,
    ) -> Self {
        let build = Arc::new(build);
        self.refine(move |r| {
            let build = build.clone();
            r.suffix(move |w, cx| build(w, cx))
        })
    }
    pub fn on_click(
        self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        let f = Arc::new(f);
        self.refine(move |r| {
            let f = f.clone();
            r.on_click(move |e, w, cx| f(e, w, cx))
        })
    }
    pub fn on_mouse_down(
        self,
        button: MouseButton,
        f: impl Fn(&MouseDownEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        let f = Arc::new(f);
        self.refine(move |r| {
            let f = f.clone();
            r.on_mouse_down(button, move |e, w, cx| f(e, w, cx))
        })
    }
    pub fn on_mouse_enter(
        self,
        f: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + Send + Sync + 'static,
    ) -> Self {
        let f = Arc::new(f);
        self.refine(move |r| {
            let f = f.clone();
            r.on_mouse_enter(move |e, w, cx| f(e, w, cx))
        })
    }

    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            rich: None,
            accessible: None,
            separator: false,
            label: label.into(),
            icon: None,
            detail: None,
            selected: false,
            disabled: false,
            size: ControlSize::Medium,
        }
    }
    pub fn icon(mut self, name: impl Into<SharedString>) -> Self {
        self.icon = Some(name.into());
        self
    }
    pub fn detail(mut self, text: impl Into<SharedString>) -> Self {
        self.detail = Some(text.into());
        self
    }
    pub fn disabled(self, value: bool) -> Self {
        Disableable::disabled(self, value)
    }
    pub fn key(&self) -> &SharedString {
        &self.key
    }
    pub fn label(&self) -> &SharedString {
        &self.label
    }
}
impl Selectable for ListItem {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    fn is_selected(&self) -> bool {
        self.selected
    }
}
fn row(
    id: impl Into<ElementId>,
    selected: bool,
    disabled: bool,
    h: Pixels,
    p: Palette,
) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .w_full()
        .h(h)
        .flex()
        .items_center()
        .gap(design::space::scaled(design::space::RELATED))
        .px(design::space::scaled(design::space::FIELD))
        .rounded(design::radius::control())
        .text_size(design::typography::body())
        .text_color(p.ink)
        .line_height(theme::line_height())
        .when_else(
            disabled,
            |d| d.opacity(design::opacity::DISABLED),
            |d| widgets::row_highlight(d, p, selected, None),
        )
}
impl RenderOnce for ListItem {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        use base::A11yDisabledExt as _;
        let p = Palette::current(cx);
        if self.separator {
            return kit_list::ListItem::new(self.key)
                .separator()
                .into_any_element();
        }
        if let Some(refine) = self.rich {
            return refine(
                kit_list::ListItem::new(self.key)
                    .accessibility_label(self.accessible.unwrap_or_else(|| self.label.clone()))
                    .disabled(self.disabled)
                    .selected(self.selected)
                    .h(height(self.size))
                    .when_some(self.icon, |d, name| d.child(crate::icon(&name, p.muted)))
                    .child(div().flex_1().truncate().child(self.label))
                    .when_some(self.detail, |d, text| {
                        d.child(div().text_color(p.muted).child(text))
                    }),
            )
            .into_any_element();
        }
        row(
            self.key,
            self.selected && !self.disabled,
            self.disabled,
            height(self.size),
            p,
        )
        .when(base::LayoutDirection::global(cx).is_rtl(), |d| {
            d.flex_row_reverse()
        })
        .when_some(self.accessible, |d, label| d.aria_label(label))
        .when(self.disabled, |d| {
            d.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(|_, _, cx| cx.stop_propagation())
        })
        .when_some(self.icon, |d, name| {
            crate::icon_motion::action_icon(d, name, p.muted, px(16.), !self.disabled)
        })
        .child(div().flex_1().min_w_0().truncate().child(self.label))
        .when_some(self.detail, |d, text| {
            d.child(
                div()
                    .max_w(relative(0.45))
                    .truncate()
                    .text_size(design::typography::caption())
                    .text_color(p.muted)
                    .child(text),
            )
        })
        .a11y_disabled(self.disabled)
        .into_any_element()
    }
}

/// Keeps source order intact when the kit requests a new filtered view.
pub struct ListModel {
    rows: Vec<ListItem>,
    has_disabled: bool,
    visible: Vec<usize>,
    size: ControlSize,
}
impl ListModel {
    fn next_enabled(&self, selected: Option<usize>, forward: bool) -> Option<usize> {
        let n = self.visible.len();
        let from =
            selected
                .filter(|&ix| ix < n)
                .unwrap_or(if forward { n.saturating_sub(1) } else { 0 });
        (1..=n)
            .map(|offset| {
                if forward {
                    (from + offset) % n
                } else {
                    (from + n - offset) % n
                }
            })
            .find(|&i| self.item(i).is_some_and(|item| !item.disabled))
    }
    pub fn item(&self, index: usize) -> Option<&ListItem> {
        self.visible.get(index).and_then(|i| self.rows.get(*i))
    }
}
pub type ListState = kit_list::ListState<ListModel>;
impl kit_list::ListDelegate for ListModel {
    type Item = ListItem;
    fn items_count(&self, _: usize, _: &App) -> usize {
        self.visible.len()
    }
    fn item_accessibility_label(&self, index: IndexPath, _: &App) -> Option<SharedString> {
        self.item(index.row)
            .map(|r| r.accessible.clone().unwrap_or_else(|| r.label.clone()))
    }
    fn render_item(
        &mut self,
        index: IndexPath,
        _: &mut Window,
        _: &mut Context<ListState>,
    ) -> Option<Self::Item> {
        let mut item = self.item(index.row)?.clone();
        item.size = self.size;
        Some(item)
    }
    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState>,
    ) {
    }
    fn perform_search(
        &mut self,
        query: &str,
        _: &mut Window,
        _: &mut Context<ListState>,
    ) -> Task<()> {
        let query = query.trim().to_lowercase();
        self.visible.clear();
        self.visible
            .extend(self.rows.iter().enumerate().filter_map(|(i, row)| {
                (query.is_empty()
                    || row.label.to_lowercase().contains(&query)
                    || row
                        .detail
                        .as_ref()
                        .is_some_and(|s| s.to_lowercase().contains(&query)))
                .then_some(i)
            }));
        Task::ready(())
    }
    fn render_empty(&mut self, _: &mut Window, _: &mut Context<ListState>) -> impl IntoElement {
        Empty::new("list-empty").title(labels().no_items)
    }
}

#[derive(IntoElement)]
pub struct List {
    scrollbar: bool,
    bounce: bool,
    state: Entity<ListState>,
    placeholder: SharedString,
    change: Option<Callback<SharedString>>,
    confirm: Option<Callback<SharedString>>,
    pub(super) size: ControlSize,
}
impl List {
    pub fn scrollbar_visible(mut self, visible: bool) -> Self {
        self.scrollbar = visible;
        self
    }
    pub fn scroll_bounce(mut self, enabled: bool) -> Self {
        self.bounce = enabled;
        self
    }

    /// Construct once inside cx.new. Call .searchable(true) on the result to enable search.
    pub fn state(
        items: impl IntoIterator<Item = ListItem>,
        w: &mut Window,
        cx: &mut Context<ListState>,
    ) -> ListState {
        let rows: Vec<_> = items.into_iter().collect();
        let visible = (0..rows.len()).collect();
        ListState::new(
            ListModel {
                has_disabled: rows.iter().any(|row| row.disabled),
                rows,
                visible,
                size: ControlSize::Medium,
            },
            w,
            cx,
        )
        .searchable(false)
    }
    pub fn new(state: &Entity<ListState>) -> Self {
        Self {
            state: state.clone(),
            placeholder: labels().search_list.into(),
            scrollbar: true,
            bounce: true,
            change: None,
            confirm: None,
            size: ControlSize::Medium,
        }
    }
    pub fn search_placeholder(mut self, text: impl Into<SharedString>) -> Self {
        self.placeholder = text.into();
        self
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    pub fn on_confirm(
        mut self,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.confirm = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for List {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        watch_selection(
            &self.state,
            |s| {
                let ix = s.selected_index()?;
                s.delegate()
                    .item(ix.row)
                    .filter(|row| !row.disabled)
                    .map(|row| row.key.clone())
            },
            self.change,
            w,
            cx,
        );
        if let Some(confirm) = self.confirm {
            let state = self.state.clone();
            watch_event(
                &self.state,
                "list-confirm",
                move |event: &ListEvent, w, cx| {
                    if let ListEvent::Confirm(ix) = event {
                        let key = state
                            .read(cx)
                            .delegate()
                            .item(ix.row)
                            .filter(|item| !item.disabled)
                            .map(|item| item.key.clone());
                        if let Some(key) = key {
                            confirm(&key, w, cx);
                        }
                    }
                },
                w,
                cx,
            );
        }
        self.state
            .update(cx, |state, _| state.delegate_mut().size = self.size);
        let list = kit_list::List::new(&self.state)
            .size_full()
            .with_size(self.size)
            .search_placeholder(self.placeholder)
            .scrollbar_visible(self.scrollbar)
            .scroll_bounce(self.bounce && !cx.reduce_motion());
        if !self.state.read(cx).delegate().has_disabled {
            return list.into_any_element();
        }
        // Kit 1.0 lacks disabled-row delegates. Only intercept arrow keys in
        // lists that need to skip disabled rows. Match the filtered order.
        let state = self.state;
        let navigate = move |forward, w: &mut Window, cx: &mut App| {
            state.update(cx, |s, cx| {
                let from = s.selected_index().map(|ix| ix.row);
                if let Some(index) = s.delegate().next_enabled(from, forward) {
                    let ix = IndexPath::new(index);
                    s.set_selected_index(Some(ix), w, cx);
                    s.scroll_to_selected_item(w, cx);
                    cx.emit(ListEvent::Select(ix));
                    cx.notify();
                }
            });
            cx.stop_propagation();
        };
        let previous = navigate.clone();
        div()
            .size_full()
            .capture_action(move |_: &base::actions::SelectUp, w, cx| previous(false, w, cx))
            .capture_action(move |_: &base::actions::SelectDown, w, cx| navigate(true, w, cx))
            .child(list)
            .into_any_element()
    }
}

type TreeMenu = Box<
    dyn Fn(
        usize,
        &TreeEntry,
        menu::PopupMenu,
        &mut Window,
        &mut Context<menu::PopupMenu>,
    ) -> menu::PopupMenu,
>;
#[derive(IntoElement)]
pub struct Tree {
    menu: Option<TreeMenu>,
    bounce: bool,
    state: Entity<TreeState>,
    change: Option<Callback<SharedString>>,
    toggle: Option<Callback<TreeEvent>>,
    pub(super) size: ControlSize,
}
impl Tree {
    pub fn context_menu(
        mut self,
        build: impl Fn(
            usize,
            &TreeEntry,
            menu::PopupMenu,
            &mut Window,
            &mut Context<menu::PopupMenu>,
        ) -> menu::PopupMenu
        + 'static,
    ) -> Self {
        self.menu = Some(Box::new(build));
        self
    }
    pub fn scroll_bounce(mut self, enabled: bool) -> Self {
        self.bounce = enabled;
        self
    }

    pub fn new(state: &Entity<TreeState>) -> Self {
        Self {
            state: state.clone(),
            change: None,
            toggle: None,
            menu: None,
            bounce: false,
            size: ControlSize::Medium,
        }
    }
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    pub fn on_toggle(mut self, f: impl Fn(&TreeEvent, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Tree {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        watch_selection(
            &self.state,
            |s| s.selected_item().map(|item| item.id.clone()),
            self.change,
            w,
            cx,
        );
        watch_event(
            &self.state,
            "tree-toggle",
            move |event: &TreeEvent, w, cx| {
                if let Some(f) = &self.toggle {
                    f(event, w, cx);
                }
            },
            w,
            cx,
        );
        let p = Palette::current(cx);
        let handle = self
            .state
            .read(cx)
            .scroll_handle()
            .0
            .borrow()
            .base_handle
            .clone();
        let h = height(self.size);
        let rtl = base::LayoutDirection::global(cx).is_rtl();
        if let Some(menu) = self.menu {
            // The Kit tree retains its selected row's keyboard menu trigger.
            return tree::Tree::new(&self.state, move |_, entry, _, w, cx| {
                let item = entry.item();
                kit_list::ListItem::new(item.id.clone())
                    .h(h)
                    .accessibility_label(item.label.clone())
                    .when_else(
                        rtl,
                        |d| d.pr(design::navigation::tree_indent(entry.depth())),
                        |d| d.pl(design::navigation::tree_indent(entry.depth())),
                    )
                    .when(entry.is_folder(), |d| {
                        d.child(super::disclosure::chevron(
                            item.id.clone().into(),
                            entry.is_expanded(),
                            p,
                            w,
                            cx,
                        ))
                    })
                    .child(div().truncate().child(item.label.clone()))
            })
            .context_menu(menu)
            .scroll_bounce(self.bounce && !cx.reduce_motion())
            .into_any_element();
        }
        let tree = base::Tree::new(&self.state)
            .size_full()
            .list_style(StyleRefinement::default().size_full())
            .item(move |_, entry, state, w, cx| {
                let item = entry.item();
                let folder = entry.is_folder();
                row(
                    item.id.clone(),
                    state.is_selected(),
                    entry.is_disabled(),
                    h,
                    p,
                )
                .when_else(
                    rtl,
                    |d| d.pr(design::navigation::tree_indent(entry.depth())),
                    |d| d.pl(design::navigation::tree_indent(entry.depth())),
                )
                .when(rtl, |d| d.flex_row_reverse())
                .gap(design::space::inside(design::space::ICON_TEXT))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .w(design::glyph::SMALL)
                        .flex_shrink_0()
                        .when(folder, |d| {
                            d.child(super::disclosure::chevron(
                                item.id.clone().into(),
                                entry.is_expanded(),
                                p,
                                w,
                                cx,
                            ))
                        }),
                )
                .map(|d| {
                    crate::icon_motion::action_icon(
                        d,
                        if folder { "FolderIcon" } else { "DocumentIcon" },
                        if folder { p.accent } else { p.muted },
                        design::glyph::DEFAULT,
                        !entry.is_disabled(),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(item.label.clone()),
                )
                .into_any_element()
            });
        div()
            .relative()
            .size_full()
            .pr(px(crate::scrollbar::SIZE))
            .child(if self.bounce && !cx.reduce_motion() {
                base::ScrollBounce::new("tree-bounce", self.state.read(cx).scroll_handle(), tree)
                    .enabled(true)
                    .into_any_element()
            } else {
                tree.into_any_element()
            })
            .child(crate::scrollbar::scrollbar("tree-scroll", &handle, p.dark))
            .into_any_element()
    }
}

/// Variable-height virtualization. Reuse the same Rc of sizes while geometry is unchanged.
/// The owner is only borrowed for visible rows and the kit's measurement probe.
#[derive(IntoElement)]
pub struct VirtualList {
    inner: base::VirtualList,
    scroll: Option<VirtualListScrollHandle>,
    id: ElementId,
}
impl VirtualList {
    pub fn new<V: Render, R: IntoElement>(
        id: impl Into<ElementId>,
        owner: Entity<V>,
        sizes: Rc<Vec<Size<Pixels>>>,
        render: impl Fn(&mut V, usize, &mut Window, &mut Context<V>) -> R + 'static,
    ) -> Self {
        let id = id.into();
        let inner = base::v_virtual_list(owner, id.clone(), sizes, move |view, range, w, cx| {
            range.map(|i| render(view, i, w, cx)).collect()
        });
        Self {
            id,
            inner,
            scroll: None,
        }
    }
    pub fn track_scroll(mut self, handle: &VirtualListScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}
impl RenderOnce for VirtualList {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.scroll.unwrap_or_else(|| {
            w.use_keyed_state((self.id, "virtual-scroll"), cx, |_, _| {
                VirtualListScrollHandle::new()
            })
            .read(cx)
            .clone()
        });
        let p = Palette::current(cx);
        div()
            .relative()
            .size_full()
            .pr(px(crate::scrollbar::SIZE))
            .child(self.inner.track_scroll(&handle))
            .child(crate::scrollbar::scrollbar(
                "virtual-scroll",
                handle.base_handle(),
                p.dark,
            ))
    }
}
