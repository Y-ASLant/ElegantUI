//! Virtual tree table with column headers, dialogs and selection helpers.
//! Column zero names each row. It stays pinned while metric columns scroll.
use super::{Column, Row, Sort};
use crate::design;
use crate::i18n::labels;
use crate::{
    Palette,
    gesture::{self, Phase},
    icon, scrollbar,
    selection::Picks,
    widgets,
};
use gpui_kit::{base::Button, prelude::FluentBuilder as _, *};
use std::{
    collections::{HashMap, HashSet},
    rc::Rc,
    sync::Arc,
    time::Instant,
};

fn row_height() -> Pixels {
    design::layout::extent(30.)
}
const EDGE: f32 = 5.;
const MIN_WIDTH: f32 = 66.;

#[derive(Clone, Debug, PartialEq)]
pub enum GridEvent {
    Selection(Vec<String>),
    ColumnsChanged,
    SortChanged(usize),
    Expanded(SharedString),
}

#[derive(Clone)]
struct Visible {
    row: Arc<Row>,
    closed: bool,
    depth: usize,
    branch: bool,
}
/// Owned by an Entity. Rows and parents use unique stable keys.
pub struct Grid {
    columns: Vec<Column>,
    defaults: Vec<Column>,
    order: Vec<usize>,
    hidden: HashSet<usize>,
    roots: Arc<Vec<Arc<Row>>>,
    row_positions: Option<HashMap<SharedString, usize>>,
    ordered_roots: Arc<Vec<Arc<Row>>>,
    /// Ranges with equal keys, reused when reversing the current column.
    ties: Vec<std::ops::Range<usize>>,
    pending: Option<(Option<Sort>, Task<()>)>,
    revision: u64,
    valid_order: bool,
    children: Arc<HashMap<SharedString, Vec<Arc<Row>>>>,
    selection: Rc<HashSet<String>>,
    cursor: Option<usize>,
    collapsed: HashSet<SharedString>,
    shown: Rc<Vec<Visible>>,
    sort: Option<Sort>,
    filters: HashMap<usize, String>,
    picks: Picks,
    primary: Option<String>,
    focus: FocusHandle,
    vertical: UniformListScrollHandle,
    horizontal: ScrollHandle,
    resizing: Option<(usize, Pixels)>,
    restored: Option<(usize, Instant)>,
    multi: bool,
}
impl EventEmitter<GridEvent> for Grid {}
impl Focusable for Grid {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl Grid {
    pub fn new(mut columns: Vec<Column>, roots: Vec<Row>, cx: &mut Context<Self>) -> Self {
        if columns.is_empty() {
            columns.push(Column::new("name", labels().name, px(120.)))
        }
        for col in &mut columns {
            col.width = col.width.max(px(MIN_WIDTH));
        }
        let mut grid = Self {
            order: (0..columns.len()).collect(),
            defaults: columns.clone(),
            columns,
            roots: unique_rows(roots).0.into(),
            row_positions: None,
            ties: vec![],
            pending: None,
            revision: 0,
            valid_order: true,
            ordered_roots: Default::default(),
            selection: Default::default(),
            cursor: None,
            children: Default::default(),
            hidden: HashSet::new(),
            collapsed: HashSet::new(),
            shown: Rc::default(),
            sort: None,
            filters: HashMap::new(),
            picks: Default::default(),
            primary: None,
            focus: cx.focus_handle().tab_stop(true),
            vertical: Default::default(),
            horizontal: ScrollHandle::new(),
            resizing: None,
            restored: None,
            multi: true,
        };
        grid.rebuild();
        grid
    }
    pub fn multi_select(mut self, enabled: bool) -> Self {
        self.multi = enabled;
        self
    }
    pub fn set_children(
        &mut self,
        key: impl Into<SharedString>,
        rows: Vec<Row>,
        cx: &mut Context<Self>,
    ) {
        let key = key.into();
        let (rows, keys) = unique_rows(rows);
        let children = Arc::make_mut(&mut self.children);
        let old = if rows.is_empty() {
            children.remove(&key)
        } else {
            children.insert(key.clone(), rows)
        };
        if !self.children.contains_key(&key) {
            self.collapsed.remove(&key);
        }
        if let Some(old) = old {
            self.discard_rows(missing_keys(&old, &keys), cx);
        }
        self.rebuild();
        cx.notify();
    }
    pub fn replace_rows(&mut self, rows: Vec<Row>, cx: &mut Context<Self>) {
        self.invalidate_sort();
        let (rows, keys) = unique_rows(rows);
        // Flat tables can be very large. Reuse the deduplication index and
        // inspect only selected keys and the range anchor, not every old row.
        let removed = if self.children.is_empty() {
            self.selection
                .iter()
                .map(String::as_str)
                .chain(self.picks.anchor())
                .filter(|key| !keys.contains(*key))
                .map(|key| SharedString::from(key.to_owned()))
                .collect()
        } else {
            missing_keys(&self.roots, &keys)
        };
        self.discard_rows(removed, cx);
        self.roots = rows.into();
        self.row_positions = None;
        self.order_roots();
        self.rebuild();
        cx.notify();
    }
    pub fn set_filter(&mut self, column: usize, query: &str, cx: &mut Context<Self>) {
        if column >= self.columns.len() {
            return;
        }
        let term = crate::search_fold::fold(query.trim());
        if self.filters.get(&column).map_or("", String::as_str) == term {
            return;
        }
        if term.is_empty() {
            self.filters.remove(&column);
        } else {
            self.filters.insert(column, term);
        }
        self.rebuild();
        self.vertical
            .0
            .borrow()
            .base_handle
            .set_offset(Point::default());
        cx.notify();
    }
    pub fn set_visible(&mut self, column: usize, visible: bool, cx: &mut Context<Self>) {
        if column == 0 || column >= self.columns.len() {
            return;
        }
        if self.hidden.contains(&column) != visible {
            return;
        }
        if visible {
            self.hidden.remove(&column);
            self.restored = Some((column, cx.background_executor().now()));
        } else {
            self.hidden.insert(column);
            if self.filters.remove(&column).is_some() {
                self.rebuild();
            }
        }
        cx.emit(GridEvent::ColumnsChanged);
        cx.notify();
    }
    pub fn move_column(&mut self, column: usize, by: isize, cx: &mut Context<Self>) {
        let Some(at) = self.order.iter().position(|&i| i == column && i != 0) else {
            return;
        };
        let to = at.saturating_add_signed(by).clamp(1, self.order.len() - 1);
        self.order.remove(at);
        self.order.insert(to, column);
        cx.emit(GridEvent::ColumnsChanged);
        cx.notify();
    }
    pub fn reset_columns(&mut self, cx: &mut Context<Self>) {
        self.columns.clone_from(&self.defaults);
        self.order = (0..self.columns.len()).collect();
        self.hidden.clear();
        self.horizontal.set_offset(Point::default());
        cx.emit(GridEvent::ColumnsChanged);
        cx.notify();
    }
    pub fn visible_columns(&self) -> impl Iterator<Item = usize> + '_ {
        self.order
            .iter()
            .copied()
            .filter(|i| !self.hidden.contains(i))
    }
    pub fn column_width(&self, i: usize) -> Option<Pixels> {
        self.columns.get(i).map(|c| c.width)
    }
    /// Selected keys in the dataset, including temporarily filtered or folded rows.
    /// Removing a record drops its key. Export is limited to visible rows.
    pub fn selected(&self) -> Vec<String> {
        if self.picks.holds(self.primary.as_deref()) {
            self.picks.keys().to_vec()
        } else {
            self.primary.iter().cloned().collect()
        }
    }

    /// Replace the selection and keyboard anchor with one visible key, or
    /// clear them with `None`. A missing or filtered key leaves both unchanged
    /// and returns `false`. Scans the current projection without scrolling.
    ///
    /// This is for restoring controlled state after paging or cancelling a
    /// navigation request. It does not emit a user `GridEvent::Selection`.
    pub fn set_selected_key(&mut self, key: Option<&str>, cx: &mut Context<Self>) -> bool {
        let position = key.and_then(|k| self.shown.iter().position(|item| item.row.key() == k));
        if key.is_some() && position.is_none() {
            return false;
        }
        self.cursor = position;
        self.primary = key.map(str::to_owned);
        self.picks.select(key);
        self.update_selection();
        cx.notify();
        true
    }

    pub fn visible_rows(&self) -> impl Iterator<Item = &Row> {
        self.shown.iter().map(|item| item.row.as_ref())
    }
    pub fn expand(&mut self, key: SharedString, cx: &mut Context<Self>) {
        if !self.children.contains_key(&key) {
            return;
        }
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key.clone());
        }
        self.rebuild();
        cx.emit(GridEvent::Expanded(key));
        cx.notify();
    }
    fn next_sort(&self, column: usize) -> Option<Sort> {
        if column >= self.columns.len() {
            return None;
        }
        let mut sort = self
            .pending
            .as_ref()
            .and_then(|(s, _)| *s)
            .or(self.sort)
            .unwrap_or(Sort {
                column: usize::MAX,
                descending: false,
            });
        sort.toggle(column);
        Some(sort)
    }

    fn invalidate_sort(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.pending = None;
    }

    /// Synchronously update visible rows. Reversals preserve input order for ties.
    pub fn sort_by(&mut self, column: usize, cx: &mut Context<Self>) {
        let Some(sort) = self.next_sort(column) else {
            return;
        };
        self.invalidate_sort();
        let previous = self.sort.replace(sort);
        if let Some(old) = previous.filter(|old| self.valid_order && old.column == column) {
            if old.descending != sort.descending {
                let len = self.ordered_roots.len();
                let rows = Arc::make_mut(&mut self.ordered_roots);
                rows.reverse();
                for range in &mut self.ties {
                    *range = len - range.end..len - range.start;
                    rows[range.clone()].reverse();
                }
            }
        } else {
            self.order_roots();
        }
        self.rebuild();
        cx.emit(GridEvent::SortChanged(column));
        cx.notify();
    }

    /// Sort a snapshot of the roots off the UI thread. The old order stays
    /// interactive until the latest request commits. Replacing rows or
    /// issuing another sort invalidates in-flight work.
    pub fn sort_by_background(&mut self, column: usize, cx: &mut Context<Self>) {
        let Some(sort) = self.next_sort(column) else {
            return;
        };
        self.schedule(Some(sort), true, cx);
    }

    /// Coalesce filter work and project the tree off the UI thread. Old rows
    /// remain available until a whole, up-to-date snapshot can be installed.
    pub fn set_filter_background(&mut self, column: usize, query: &str, cx: &mut Context<Self>) {
        if column >= self.columns.len() {
            return;
        }
        let term = crate::search_fold::fold(query.trim());
        if self.filters.get(&column).map_or("", String::as_str) == term {
            return;
        }
        if term.is_empty() {
            self.filters.remove(&column);
        } else {
            self.filters.insert(column, term);
        }
        let order = self.pending.as_ref().and_then(|(s, _)| *s).or(self.sort);
        self.schedule(order, order != self.sort, cx);
        self.vertical
            .0
            .borrow()
            .base_handle
            .set_offset(Point::default());
    }

    /// Remove detached subtrees, stale range anchors and deleted selections.
    /// Filtering and folding only change the projection and never call this.
    fn discard_rows(
        &mut self,
        mut removed: HashSet<SharedString>,
        cx: &mut Context<Self>,
    ) -> HashSet<SharedString> {
        if removed.is_empty() {
            return removed;
        }
        if !self.children.is_empty() {
            let mut pending = removed.iter().cloned().collect::<Vec<_>>();
            let branches = Arc::make_mut(&mut self.children);
            while let Some(key) = pending.pop() {
                if let Some(rows) = branches.remove(&key) {
                    for row in rows {
                        if removed.insert(row.key.clone()) {
                            pending.push(row.key.clone());
                        }
                    }
                }
            }
        }
        self.collapsed.retain(|key| !removed.contains(key));
        let changed = self
            .selection
            .iter()
            .any(|key| removed.contains(key.as_str()));
        self.primary = self
            .picks
            .forget(self.primary.as_deref(), |key| removed.contains(key));
        if changed {
            self.update_selection();
            cx.emit(GridEvent::Selection(self.selected()));
        }
        removed
    }

    /// Replace or append roots by stable key, preserving unaffected row data.
    /// Removals are applied first. Only the last update per key is retained.
    pub fn patch_rows(
        &mut self,
        updates: impl IntoIterator<Item = Row>,
        removed: &[SharedString],
        cx: &mut Context<Self>,
    ) {
        let order = self.pending.as_ref().and_then(|(s, _)| *s).or(self.sort);
        self.invalidate_sort();
        self.valid_order = false;
        if !removed.is_empty() {
            let removed: HashSet<_> = removed.iter().cloned().collect();
            Arc::make_mut(&mut self.roots).retain(|row| !removed.contains(&row.key));
            let removed = self.discard_rows(removed, cx);
            if !self.children.is_empty() {
                let collapsed = &mut self.collapsed;
                Arc::make_mut(&mut self.children).retain(|parent, rows| {
                    rows.retain(|row| !removed.contains(&row.key));
                    if rows.is_empty() {
                        collapsed.remove(parent);
                        return false;
                    }
                    true
                });
            }
            self.row_positions = None;
            // Keep the old order usable until the background job finishes,
            // without exposing deleted rows or rerunning filters on the UI thread.
            Rc::make_mut(&mut self.shown).retain(|item| !removed.contains(&item.row.key));
            self.cursor = self
                .primary
                .as_deref()
                .and_then(|key| self.shown.iter().position(|item| item.row.key() == key));
        }
        let roots = Arc::make_mut(&mut self.roots);
        let positions = self.row_positions.get_or_insert_with(|| {
            roots
                .iter()
                .enumerate()
                .map(|(i, row)| (row.key.clone(), i))
                .collect()
        });
        for row in updates {
            let i = *positions.entry(row.key.clone()).or_insert(roots.len());
            if i == roots.len() {
                roots.push(Arc::new(row))
            } else {
                roots[i] = Arc::new(row);
            }
        }
        self.schedule(order, true, cx);
    }

    fn schedule(&mut self, order: Option<Sort>, reorder: bool, cx: &mut Context<Self>) {
        self.invalidate_sort();
        let revision = self.revision;
        let reorder = reorder || !self.valid_order;
        let roots = if !reorder && order.is_some() {
            self.ordered_roots.clone()
        } else {
            self.roots.clone()
        };
        let projection = self.projection(order);
        let task = cx.background_executor().spawn(async move {
            let (roots, ties) = if let Some(sort) = order.filter(|_| reorder) {
                let mut sorted = roots.to_vec();
                let ties = stable_sort(&mut sorted, sort);
                (Arc::new(sorted), Some(ties))
            } else {
                (roots, None)
            };
            let visible = projection.collect(&roots, Vec::new());
            (roots, ties, projection, visible)
        });
        let commit = cx.spawn(async move |owner, cx| {
            let (roots, ties, projection, shown) = task.await;
            let _ = owner.update(cx, |grid, cx| {
                if revision != grid.revision {
                    return;
                }
                grid.pending = None;
                let old = grid.sort;
                grid.sort = order;
                grid.valid_order = true;
                if let Some(ties) = ties {
                    grid.ties = ties;
                    grid.ordered_roots = roots;
                }
                if projection.filters == grid.filters
                    && projection.collapsed == grid.collapsed
                    && Arc::ptr_eq(&projection.children, &grid.children)
                {
                    let previous = std::mem::take(&mut grid.shown);
                    grid.install(shown);
                    if let Ok(rows) = Rc::try_unwrap(previous)
                        && rows.len() >= 4096
                    {
                        cx.background_executor()
                            .spawn(async move { drop(rows) })
                            .detach();
                    }
                } else {
                    grid.rebuild();
                }
                if let Some(sort) = order.filter(|_| order != old) {
                    cx.emit(GridEvent::SortChanged(sort.column));
                }
                cx.notify();
            });
        });
        self.pending = Some((order, commit));
        cx.notify();
    }

    pub fn is_updating(&self) -> bool {
        self.pending.is_some()
    }

    pub fn is_sorting(&self) -> bool {
        self.pending
            .as_ref()
            .is_some_and(|(order, _)| order.is_some() && (*order != self.sort || !self.valid_order))
    }

    /// Header clicks use a background job for large, unsorted columns.
    fn request_sort(&mut self, column: usize, cx: &mut Context<Self>) {
        if self.roots.len() >= 4096
            && (!self.children.is_empty() || self.sort.is_none_or(|s| s.column != column))
        {
            self.sort_by_background(column, cx);
        } else {
            self.sort_by(column, cx);
        }
    }
    pub fn export_tsv(&self, only_selection: bool) -> String {
        let selected = self.selection.clone();
        let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut rows = vec![
            self.visible_columns()
                .map(|i| clean(&self.columns[i].title))
                .collect::<Vec<_>>()
                .join("\t"),
        ];
        for row in self
            .visible_rows()
            .filter(|r| !only_selection || selected.contains(r.key()))
        {
            rows.push(
                self.visible_columns()
                    .map(|i| clean(field(row, i)))
                    .collect::<Vec<_>>()
                    .join("\t"),
            );
        }
        rows.join("\r\n")
    }
    // Flat data is deduplicated once on input. A filter change only rebuilds
    // the visible references, never copying cell text or the cell vectors.
    fn order_roots(&mut self) {
        self.valid_order = true;
        if let Some(order) = self.sort {
            // Sorting only on sort/data mutations keeps filters linear and
            // always breaks ties using the original order supplied by the caller.
            let rows = Arc::make_mut(&mut self.ordered_roots);
            rows.clear();
            rows.extend_from_slice(&self.roots);
            self.ties = stable_sort(rows, order);
        }
    }
    fn projection(&self, sort: Option<Sort>) -> Projection {
        Projection {
            sort,
            children: self.children.clone(),
            filters: self.filters.clone(),
            collapsed: self.collapsed.clone(),
        }
    }
    fn rebuild(&mut self) {
        let shown = Rc::try_unwrap(std::mem::take(&mut self.shown)).unwrap_or_default();
        let rows = if self.valid_order && self.sort.is_some() {
            &self.ordered_roots
        } else {
            &self.roots
        };
        self.install(self.projection(self.sort).collect(rows, shown));
    }
    fn install(&mut self, shown: Vec<Visible>) {
        // A projection may change without the underlying selection changing.
        self.cursor = self
            .primary
            .as_deref()
            .and_then(|key| shown.iter().position(|v| v.row.key() == key));
        self.shown = Rc::new(shown);
    }

    fn update_selection(&mut self) {
        let selected = Rc::make_mut(&mut self.selection);
        selected.clear();
        if self.picks.holds(self.primary.as_deref()) {
            selected.extend(self.picks.keys().iter().cloned());
        } else {
            selected.extend(self.primary.iter().cloned());
        }
    }

    fn choose(&mut self, index: usize, m: Modifiers, cx: &mut Context<Self>) {
        let Some(item) = self.shown.get(index) else {
            return;
        };
        let key = item.row.key();
        self.primary = if self.multi && m.shift {
            let order = self
                .shown
                .iter()
                .map(|item| item.row.key())
                .collect::<Vec<_>>();
            self.picks.range(
                self.primary.as_deref(),
                &order,
                key,
                m.control || m.platform,
            )
        } else if self.multi && (m.control || m.platform) {
            self.picks.toggle(self.primary.as_deref(), key)
        } else {
            self.picks.select(Some(key));
            Some(key.into())
        };
        self.cursor = if self.primary.as_deref() == Some(key) {
            Some(index)
        } else {
            self.shown
                .iter()
                .position(|r| Some(r.row.key()) == self.primary.as_deref())
        };
        self.update_selection();
        cx.emit(GridEvent::Selection(self.selected()));
        cx.notify();
    }
    fn keyboard(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        let m = event.keystroke.modifiers;
        let at = self.cursor;
        let last = self.shown.len().saturating_sub(1);
        let page = (f32::from(self.vertical.0.borrow().base_handle.bounds().size.height)
            / f32::from(row_height()))
        .floor()
        .max(1.) as usize;
        match event.keystroke.key.as_str() {
            "a" if self.multi && (m.control || m.platform) => {
                let order = self
                    .shown
                    .iter()
                    .map(|item| item.row.key())
                    .collect::<Vec<_>>();
                self.primary = self.picks.all(self.primary.as_deref(), &order);
                self.cursor = self
                    .cursor
                    .or_else(|| (!self.shown.is_empty()).then_some(0));
                self.update_selection();
                cx.emit(GridEvent::Selection(self.selected()));
                cx.notify();
            }
            "c" if m.control || m.platform => {
                cx.write_to_clipboard(ClipboardItem::new_string(self.export_tsv(true)))
            }
            "enter" | "space" if at.is_some() => {
                let Some(index) = at else { return };
                if self.shown[index].branch && event.keystroke.key == "enter" {
                    self.expand(self.shown[index].row.key.clone(), cx);
                } else {
                    self.choose(index, m, cx);
                }
            }
            "left" | "right" => {
                if let Some(i) = at {
                    let key = self.shown[i].row.key.clone();
                    if self.collapsed.contains(&key) == (event.keystroke.key == "right") {
                        self.expand(key, cx)
                    }
                }
            }
            key => {
                let next = match key {
                    "up" => at.unwrap_or(0).saturating_sub(1),
                    "down" => at.map_or(0, |i| (i + 1).min(last)),
                    "pageup" => at.unwrap_or(0).saturating_sub(page),
                    "pagedown" => at.unwrap_or(0).saturating_add(page).min(last),
                    "home" => 0,
                    "end" => last,
                    _ => return,
                };
                self.choose(next, m, cx);
                self.vertical.scroll_to_item(next, ScrollStrategy::Nearest);
            }
        }
        cx.stop_propagation();
    }
    fn header(&self, i: usize, p: Palette, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let column = &self.columns[i];
        let sorted = self.sort.filter(|s| s.column == i);
        let view = cx.weak_entity();
        let handle = gesture::grip(
            SharedString::from(format!("resize-{}", column.id)),
            w,
            cx,
            move |event, _, cx| {
                let _ = view.update(cx, |grid, cx| {
                    match event.phase() {
                        Phase::Start => grid.resizing = Some((i, grid.columns[i].width)),
                        phase => {
                            if let Some((col, width)) = grid.resizing
                                && col == i
                            {
                                grid.columns[i].width = if phase == Phase::Cancel {
                                    width
                                } else {
                                    (width + event.delta().x).clamp(px(MIN_WIDTH), px(640.))
                                };
                                if phase != Phase::Move {
                                    grid.resizing = None;
                                    if phase == Phase::End && grid.columns[i].width != width {
                                        cx.emit(GridEvent::ColumnsChanged);
                                    }
                                }
                            }
                        }
                    }
                    cx.notify();
                });
            },
        )
        .flex_shrink_0()
        .debug_selector(|| format!("resize-col-{i}"))
        .w(px(EDGE * 2.))
        .cursor(CursorStyle::ResizeColumn)
        .hover(move |s| s.bg(p.accent.opacity(0.18)))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |grid, ev: &MouseDownEvent, _, cx| {
                if ev.click_count == 2 {
                    grid.columns[i].width = grid.defaults[i].width;
                    grid.resizing = None;
                    cx.emit(GridEvent::ColumnsChanged);
                    cx.notify();
                }
            }),
        );
        let now = cx.background_executor().now();
        let wash = self
            .restored
            .filter(|(col, _)| *col == i && !cx.reduce_motion())
            .map(|(_, at)| now.saturating_duration_since(at).as_secs_f32() / 0.7)
            .filter(|t| *t < 1.);
        let mut cell = div()
            .flex()
            .relative()
            .w(column.width)
            .h_full()
            .flex_shrink_0()
            .border_r_1()
            .border_color(p.stroke);
        if let Some(t) = wash {
            crate::motion::request_frame(w, cx);
            cell = cell.bg(p.accent.opacity(0.18 * (1. - t).max(0.)));
        }
        cell.child(
            Button::new(column.id.clone())
                .line_height(crate::theme::line_height())
                .flex_1()
                .min_w_0()
                .role(Role::ColumnHeader)
                .accessibility_label(column.title.clone())
                .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
                .h_full()
                .justify_start()
                .pl_2()
                .gap_1()
                .hover(move |s| s.bg(p.hover))
                .active(move |s| s.bg(p.press))
                .child(div().min_w_0().truncate().child(column.title.clone()))
                .when(self.filters.contains_key(&i), |b| {
                    b.child(icon("FilterIcon", p.accent).size(design::glyph::SMALL))
                })
                .when_some(sorted, |b, order| {
                    b.child(
                        icon(
                            if order.descending {
                                "ChevronDown"
                            } else {
                                "ChevronUp"
                            },
                            p.accent,
                        )
                        .size(design::glyph::SMALL),
                    )
                })
                .on_click(cx.listener(move |grid, _, _, cx| grid.request_sort(i, cx))),
        )
        .child(handle)
    }
}

struct Projection {
    sort: Option<Sort>,
    children: Arc<HashMap<SharedString, Vec<Arc<Row>>>>,
    filters: HashMap<usize, String>,
    collapsed: HashSet<SharedString>,
}

impl Projection {
    fn collect(&self, roots: &[Arc<Row>], mut shown: Vec<Visible>) -> Vec<Visible> {
        shown.clear();
        shown.reserve(roots.len());
        if self.children.is_empty() {
            shown.extend(
                roots
                    .iter()
                    .filter(|row| self.matches(row))
                    .map(|row| Visible {
                        row: row.clone(),
                        depth: 0,
                        branch: false,
                        closed: false,
                    }),
            );
        } else {
            self.flatten(roots, 0, &mut HashSet::new(), &mut shown);
        }
        shown
    }
    fn matches(&self, row: &Row) -> bool {
        self.filters.is_empty()
            || self
                .filters
                .iter()
                .all(|(i, query)| crate::search_fold::contains(field(row, *i), query))
    }
    fn flatten(
        &self,
        rows: &[Arc<Row>],
        depth: usize,
        visited: &mut HashSet<SharedString>,
        out: &mut Vec<Visible>,
    ) {
        let filtering = !self.filters.is_empty();

        let mut sorted;
        let rows = if let Some(order) = self.sort.filter(|_| depth > 0) {
            sorted = rows.to_vec();
            sorted.sort_by(|a, b| order.compare(a, b));
            &sorted[..]
        } else {
            rows
        };
        for row in rows {
            if !visited.insert(row.key.clone()) {
                continue;
            }
            let matches = self.matches(row);
            let children = self.children.get(&row.key);
            if !matches && children.is_none() {
                continue;
            }
            let index = out.len();
            let closed = children.is_some() && !filtering && self.collapsed.contains(&row.key);
            out.push(Visible {
                row: row.clone(),
                depth,
                branch: children.is_some(),
                closed,
            });
            if let Some(children) = children
                && !closed
            {
                self.flatten(children, depth + 1, visited, out);
            }
            if !matches && out.len() == index + 1 {
                out.pop();
            }
        }
    }
}
fn stable_sort(rows: &mut [Arc<Row>], order: Sort) -> Vec<std::ops::Range<usize>> {
    rows.sort_by(|a, b| order.compare(a, b));
    let mut ties = Vec::new();
    let mut offset = 0;
    for group in rows.chunk_by(|a, b| order.compare(a, b).is_eq()) {
        if group.len() > 1 {
            ties.push(offset..offset + group.len());
        }
        offset += group.len();
    }
    ties
}

fn unique_rows(mut rows: Vec<Row>) -> (Vec<Arc<Row>>, HashSet<SharedString>) {
    let mut seen = HashSet::with_capacity(rows.len());
    rows.retain(|r| seen.insert(r.key.clone()));
    (rows.into_iter().map(Arc::new).collect(), seen)
}

fn missing_keys(old: &[Arc<Row>], keys: &HashSet<SharedString>) -> HashSet<SharedString> {
    old.iter()
        .filter(|row| !keys.contains(&row.key))
        .map(|row| row.key.clone())
        .collect()
}
fn field(row: &Row, column: usize) -> &str {
    if column == 0 {
        row.title()
    } else {
        row.values.get(column - 1).map_or("", |v| v.label.as_ref())
    }
}

impl Render for Grid {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::current(cx);
        let fixed = self.columns[0].width;
        let columns = self.visible_columns().skip(1).collect::<Vec<_>>();
        let total = columns
            .iter()
            .fold(px(0.), |sum, &i| sum + self.columns[i].width);
        let shift = self.horizontal.offset().x;
        // A variable-width horizontal window complements uniform_list's
        // vertical virtualization. Preserve the full scroll extent below.
        let count = columns.len();
        let viewport = self.horizontal.bounds().size.width;
        let viewport = if viewport > px(0.) {
            viewport
        } else {
            w.viewport_size().width
        };
        let mut skipped = px(0.);
        let mut first = 0;
        while first < count && skipped + self.columns[columns[first]].width < -shift - px(96.) {
            skipped += self.columns[columns[first]].width;
            first += 1;
        }
        let mut end = first;
        let mut edge = skipped;
        while end < count && edge < viewport - shift + px(96.) {
            edge += self.columns[columns[end]].width;
            end += 1;
        }
        let columns = &columns[first..end];
        let shift = shift + skipped;
        let header = div()
            .h(design::layout::extent(34.))
            .flex_shrink_0()
            .flex()
            .border_b_1()
            .border_color(p.stroke)
            .child(self.header(0, p, w, cx))
            .child(
                div().flex_1().min_w_0().overflow_hidden().child(
                    div()
                        .relative()
                        .left(shift)
                        .flex()
                        .w(total)
                        .h_full()
                        .children(columns.iter().map(|&i| self.header(i, p, w, cx))),
                ),
            );
        let data = self.shown.clone();
        let selected = self.selection.clone();

        let metrics = columns
            .iter()
            .map(|&i| (i, self.columns[i].clone()))
            .collect::<Vec<_>>();
        let owner = cx.weak_entity();
        let row_count = data.len();
        let pitch = row_height();
        let list = uniform_list("grid-rows", data.len(), move |range, _, _| {
            #[cfg(feature = "ui-tests")]
            crate::motion::trace::grid_range(range.len(), 1 + metrics.len());
            range
                .map(|i| {
                    let item = &data[i];
                    let row = &item.row;
                    let key = row.key.clone();
                    let chosen = selected.contains(row.key());
                    let expand = owner.clone();
                    let pick = owner.clone();
                    let pick_key = key.clone();
                    let closed = item.closed;
                    div()
                        .id(key.clone())
                        .role(Role::Row)
                        .aria_row_index(i)
                        .aria_selected(chosen)
                        .aria_label(row.title.clone())
                        .aria_level(item.depth + 1)
                        .when(item.branch, |d| d.aria_expanded(!closed))
                        .relative()
                        .flex()
                        .items_center()
                        .h(pitch)
                        .rounded(design::radius::inset())
                        .whitespace_nowrap()
                        .map(|d| {
                            widgets::row_highlight(
                                d,
                                p,
                                chosen,
                                row.group.map(|tone| tone.opacity(0.10)),
                            )
                        })
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .h_full()
                                .w(fixed)
                                .id("name-cell")
                                .role(Role::RowHeader)
                                .aria_column_index(0)
                                .gap_1()
                                .pl(px(6. + item.depth as f32 * 14.))
                                .pr_1()
                                .overflow_hidden()
                                .border_r_1()
                                .border_color(p.stroke)
                                .flex_shrink_0()
                                .when(item.branch, |d| {
                                    d.child(
                                        Button::new("expander")
                                            .debug_selector(|| format!("expand-{}", row.key()))
                                            .size_5()
                                            .rounded(design::radius::inset())
                                            .hover(move |s| s.bg(p.hover_strong))
                                            .accessibility_label(if closed {
                                                labels().expand
                                            } else {
                                                labels().collapse
                                            })
                                            .active(move |s| s.bg(p.press))
                                            .child(crate::component::RowChevron(!closed))
                                            .on_click(move |_, _, cx| {
                                                cx.stop_propagation();
                                                let _ = expand
                                                    .update(cx, |g, cx| g.expand(key.clone(), cx));
                                            }),
                                    )
                                })
                                .child(
                                    icon(&row.glyph, row.group.unwrap_or(p.accent))
                                        .size(design::glyph::INLINE),
                                )
                                .child(div().min_w_0().truncate().child(row.title.clone())),
                        )
                        .child(
                            div().min_w_0().flex_1().h_full().overflow_hidden().child(
                                div()
                                    .relative()
                                    .left(shift)
                                    .w(total)
                                    .h_full()
                                    .flex()
                                    .children(metrics.iter().enumerate().map(
                                        |(position, (col, c))| {
                                            let value = row.value(*col - 1).unwrap_or(0.);
                                            div()
                                                .id(c.id.clone())
                                                .role(Role::GridCell)
                                                .aria_column_index(first + position + 1)
                                                .aria_label(format!(
                                                    "{} {}",
                                                    c.title,
                                                    field(row, *col)
                                                ))
                                                .flex_shrink_0()
                                                .w(c.width)
                                                .px_2()
                                                .h_full()
                                                .flex()
                                                .items_center()
                                                .justify_end()
                                                .bg(p.heat.opacity(c.opacity(value)))
                                                .child(
                                                    div()
                                                        .min_w_0()
                                                        .truncate()
                                                        .child(field(row, *col).to_owned()),
                                                )
                                        },
                                    )),
                            ),
                        )
                        .on_click(move |ev, w, cx| {
                            let _ = pick.update(cx, |grid, cx| {
                                if grid
                                    .shown
                                    .get(i)
                                    .is_some_and(|item| item.row.key == pick_key)
                                {
                                    grid.focus.focus(w, cx);
                                    grid.choose(i, ev.modifiers(), cx);
                                }
                            });
                        })
                })
                .collect()
        })
        .track_scroll(&self.vertical)
        .size_full();
        let y = self.vertical.0.borrow().base_handle.clone();
        div()
            .id("grid")
            .debug_selector(|| "elegant-grid".into())
            .role(if self.children.is_empty() {
                Role::Grid
            } else {
                Role::TreeGrid
            })
            .aria_row_count(row_count)
            .aria_column_count(count + 1)
            .focus_visible(move |s| s.shadow(widgets::keyboard_outline(p)))
            .size_full()
            .flex()
            .flex_col()
            .relative()
            .track_focus(&self.focus)
            .tab_stop(true)
            .on_key_down(cx.listener(Self::keyboard))
            .child(header)
            .child(div().flex_1().min_h_0().relative().when_else(
                self.shown.is_empty(),
                |d| d.p_3().text_color(p.muted).child(labels().no_matches),
                |d| {
                    d.child(list).child(
                        scrollbar::scrollbar("grid-y", &y, p.dark)
                            .horizontal_wheel(&self.horizontal),
                    )
                },
            ))
            .child(
                div()
                    .ml(fixed)
                    .h(px(scrollbar::SIZE))
                    .flex_shrink_0()
                    .relative()
                    .child(
                        div()
                            .id("columns")
                            .size_full()
                            .track_scroll(&self.horizontal)
                            .overflow_x_scroll()
                            .child(div().w(total).h(px(1.))),
                    )
                    .child(scrollbar::scrollbar("grid-x", &self.horizontal, p.dark).horizontal()),
            )
    }
}

/// Place this editor beside the grid or in a panel. Observe the grid to redraw an external editor.
pub fn column_editor(grid: &Entity<Grid>, cx: &App) -> Div {
    let g = grid.read(cx);
    let p = Palette::current(cx);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children(g.order.iter().copied().skip(1).enumerate().map(|(pos, i)| {
            let name = g.columns[i].title.clone();
            let visible = !g.hidden.contains(&i);
            let target = grid.downgrade();
            div()
                .id(("column", i))
                .flex()
                .items_center()
                .gap_1()
                .h(px(34.))
                .child(
                    Button::new("toggle")
                        .line_height(crate::theme::line_height())
                        .flex_1()
                        .h_full()
                        .gap_2()
                        .justify_start()
                        .rounded(design::radius::control())
                        .hover(move |s| s.bg(p.hover))
                        .relative()
                        .active(move |s| s.bg(p.press))
                        .map(|b| {
                            crate::icon_motion::action_icon(
                                b,
                                if visible {
                                    "CheckIcon"
                                } else {
                                    "SquareDashedIcon"
                                },
                                if visible { p.accent } else { p.muted },
                                px(16.),
                                true,
                            )
                        })
                        .child(name)
                        .on_click(move |_, _, cx| {
                            let _ = target.update(cx, |g, cx| g.set_visible(i, !visible, cx));
                        }),
                )
                .children(
                    [
                        (-1, "ChevronUp", labels().move_up, pos == 0),
                        (
                            1,
                            "ChevronDown",
                            labels().move_down,
                            pos + 2 == g.order.len(),
                        ),
                    ]
                    .map(|(by, glyph, label, disabled)| {
                        let owner = grid.downgrade();
                        Button::new(glyph)
                            .size_6()
                            .accessibility_label(label)
                            .disabled(disabled)
                            .rounded(design::radius::control())
                            .hover(move |s| s.bg(p.hover))
                            .relative()
                            .active(move |s| s.bg(p.press))
                            .map(|b| {
                                crate::icon_motion::action_icon(
                                    b,
                                    glyph,
                                    if disabled { p.faint } else { p.ink },
                                    px(16.),
                                    !disabled,
                                )
                            })
                            .on_click(move |_, _, cx| {
                                let _ = owner.update(cx, |g, cx| g.move_column(i, by, cx));
                            })
                    }),
                )
        }))
}
