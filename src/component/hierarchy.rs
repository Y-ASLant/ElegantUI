//! Hierarchical choices. Branches and selected leaves are identified by stable keys.
use super::*;
use crate::{design, search_fold};
use std::collections::HashSet;

#[derive(Clone, Debug)]
pub struct ChoiceNode {
    key: SharedString,
    label: SharedString,
    children: Vec<Self>,
    lazy: bool,
    pub(super) disabled: bool,
}
impl ChoiceNode {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            children: vec![],
            lazy: false,
            disabled: false,
        }
    }
    pub fn child(mut self, value: Self) -> Self {
        self.children.push(value);
        self
    }
    pub fn children(mut self, values: impl IntoIterator<Item = Self>) -> Self {
        self.children.extend(values);
        self
    }
    /// A leaf marked lazy requests its children once selected in a cascader.
    pub fn lazy(mut self, value: bool) -> Self {
        self.lazy = value;
        self
    }
    pub fn key(&self) -> &SharedString {
        &self.key
    }
    pub fn label(&self) -> &SharedString {
        &self.label
    }
    fn matches(&self, term: &str) -> bool {
        search_fold::contains(&self.label, term) || self.children.iter().any(|c| c.matches(term))
    }
    fn leaves(&self, keys: &mut Vec<SharedString>) {
        if self.disabled {
            return;
        }
        if self.children.is_empty() {
            keys.push(self.key.clone());
        } else {
            for item in &self.children {
                item.leaves(keys);
            }
        }
    }
}

macro_rules! choices {
    ($name:ident) => {
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            nodes: Vec<ChoiceNode>,
            selection: Vec<SharedString>,
            label: SharedString,
            change: Option<Callback<[SharedString]>>,
            pub(super) size: ControlSize,
            pub(super) disabled: bool,
        }
        impl $name {
            pub fn new(id: impl Into<ElementId>) -> Self {
                Self {
                    id: id.into(),
                    nodes: vec![],
                    selection: vec![],
                    label: crate::i18n::labels().select.into(),
                    change: None,
                    size: ControlSize::Medium,
                    disabled: false,
                }
            }
            pub fn item(mut self, node: ChoiceNode) -> Self {
                self.nodes.push(node);
                self
            }
            pub fn items(mut self, nodes: impl IntoIterator<Item = ChoiceNode>) -> Self {
                self.nodes.extend(nodes);
                self
            }
            pub fn selected(
                mut self,
                keys: impl IntoIterator<Item = impl Into<SharedString>>,
            ) -> Self {
                self.selection = keys.into_iter().map(Into::into).collect();
                self
            }
            pub fn placeholder(mut self, hint: impl Into<SharedString>) -> Self {
                self.label = hint.into();
                self
            }
            pub fn on_change(
                mut self,
                f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
            ) -> Self {
                self.change = Some(Rc::new(f));
                self
            }
        }
    };
}
choices!(TreeSelect);
choices!(TransferList);

struct TreeUi {
    query: Entity<InputState>,
    closed: HashSet<SharedString>,
}
impl TreeSelect {
    fn rows(&self, state: &Entity<TreeUi>, term: &str, cx: &App) -> Vec<Div> {
        let mut result = vec![];
        let mut stack: Vec<_> = self
            .nodes
            .iter()
            .rev()
            .map(|node| (node, 0usize, false))
            .collect();
        let p = Palette::current(cx);
        let selected = Rc::new(self.selection.clone());
        while let Some((node, level, inherited)) = stack.pop() {
            if !node.matches(term) {
                continue;
            }
            let key = node.key.clone();
            let branch = !node.children.is_empty();
            let closed = term.is_empty() && state.read(cx).closed.contains(&key);
            let disabled = self.disabled || inherited || node.disabled;
            if !closed {
                stack.extend(node.children.iter().rev().map(|c| (c, level + 1, disabled)));
            }
            let mut leaves = vec![];
            node.leaves(&mut leaves);
            let count = leaves.iter().filter(|k| selected.contains(k)).count();
            let all = count > 0 && count == leaves.len();
            let change = self.change.clone();
            let current = selected.clone();
            let local = state.clone();
            let fold = key.clone();
            let fold_disabled = disabled || !term.is_empty();
            let row = div()
                .flex()
                .items_center()
                .pl(px(level.min(8) as f32 * 14.))
                .min_h(height(self.size))
                .when_else(
                    branch,
                    |row| {
                        row.child(
                            base::Button::new((ElementId::from(key.clone()), "branch"))
                                .size(px(24.))
                                .aria_expanded(!closed)
                                .accessibility_label(node.label.clone())
                                .rounded(design::radius::control())
                                .when(!fold_disabled, |b| {
                                    b.hover(move |d| d.bg(p.hover))
                                        .active(move |d| d.bg(p.press))
                                        .focus_visible(move |d| {
                                            d.shadow(widgets::keyboard_outline(p))
                                        })
                                })
                                .disabled(fold_disabled)
                                .child(
                                    crate::icon(
                                        if closed {
                                            "ChevronRight"
                                        } else {
                                            "ChevronDown"
                                        },
                                        p.muted,
                                    )
                                    .size(px(14.)),
                                )
                                .on_click(move |_, w, cx| {
                                    local.update(cx, |state, _| {
                                        if !state.closed.remove(&fold) {
                                            state.closed.insert(fold.clone());
                                        }
                                    });
                                    w.refresh();
                                }),
                        )
                    },
                    |row| row.child(div().w(px(24.))),
                )
                .child(
                    Checkbox::new(key)
                        .list_row()
                        .label(node.label.clone())
                        .checked(all)
                        .indeterminate(count > 0 && !all)
                        .disabled(disabled || leaves.is_empty())
                        .with_size(self.size)
                        .on_change(move |_, w, cx| {
                            let mut next = current.as_ref().clone();
                            if all {
                                next.retain(|k| !leaves.contains(k));
                            } else {
                                for k in &leaves {
                                    if !next.contains(k) {
                                        next.push(k.clone());
                                    }
                                }
                            }
                            if let Some(f) = &change {
                                f(&next, w, cx);
                            }
                        }),
                );
            result.push(row);
        }
        result
    }
}
impl RenderOnce for TreeSelect {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state((self.id.clone(), "tree-choices"), cx, |w, cx| TreeUi {
            query: cx.new(|cx| InputState::new(w, cx)),
            closed: Default::default(),
        });
        let input = state.read(cx).query.clone();
        let term = search_fold::fold(input.read(cx).value().trim());
        let title = if self.selection.is_empty() {
            self.label.clone()
        } else {
            format!("{} · {}", self.label, self.selection.len()).into()
        };
        Popover::new(self.id.clone())
            .label(title)
            .icon("ChevronDown")
            .width(px(292.))
            .with_size(self.size)
            .disabled(self.disabled)
            .content(move |_, _, cx| {
                let rows = self.rows(&state, &term, cx);
                let empty = rows.is_empty();
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        SearchField::new(&input)
                            .placeholder(crate::i18n::labels().search_options)
                            .on_change(|_, w, _| w.refresh()),
                    )
                    .child(
                        div()
                            .id("tree-items")
                            .max_h(px(240.))
                            .overflow_y_scroll()
                            .children(rows)
                            .when(empty, |d| d.child(crate::i18n::labels().no_matches)),
                    )
            })
    }
}

#[derive(IntoElement)]
pub struct Cascader {
    id: ElementId,
    nodes: Vec<ChoiceNode>,
    path: Vec<SharedString>,
    load: Option<Callback<[SharedString]>>,
    change: Option<Callback<[SharedString]>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl Cascader {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            nodes: vec![],
            path: vec![],
            load: None,
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    pub fn item(mut self, item: ChoiceNode) -> Self {
        self.nodes.push(item);
        self
    }
    pub fn items(mut self, nodes: impl IntoIterator<Item = ChoiceNode>) -> Self {
        self.nodes.extend(nodes);
        self
    }
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.path = keys.into_iter().map(Into::into).collect();
        self
    }
    pub fn on_request(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.load = Some(Rc::new(f));
        self
    }
    pub fn on_change(
        mut self,
        f: impl Fn(&[SharedString], &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Cascader {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut root = div().id(self.id).flex().flex_wrap().items_center().gap_1();
        let mut items = &self.nodes;
        let mut prefix = Vec::new();
        loop {
            let level = prefix.len();
            let mut field = Select::new(("level", level))
                .disabled(self.disabled || items.is_empty())
                .with_size(self.size);
            let mut pending = vec![];
            for n in items.iter().filter(|n| !n.disabled) {
                field = field.item(n.key.clone(), n.label.clone());
                if n.lazy && n.children.is_empty() {
                    pending.push(n.key.clone());
                }
            }
            let chosen = self
                .path
                .get(level)
                .and_then(|k| items.iter().find(|n| !n.disabled && n.key == *k));
            if let Some(node) = chosen {
                field = field.selected(node.key.clone());
            }
            let prior = prefix.clone();
            let (change, load) = (self.change.clone(), self.load.clone());
            root = root.child(field.on_change(move |key, w, cx| {
                let mut path = prior.clone();
                path.push(key.clone());
                if let Some(f) = &change {
                    f(&path, w, cx);
                }
                if pending.contains(key)
                    && let Some(f) = &load
                {
                    f(&path, w, cx);
                }
            }));
            let Some(n) = chosen else { break };
            if n.children.is_empty() {
                if n.lazy {
                    root = root.child(Spinner::new("loading").small());
                }
                break;
            }
            prefix.push(n.key.clone());
            items = &n.children;
        }
        root
    }
}

impl RenderOnce for TransferList {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let marks = w.use_keyed_state((self.id.clone(), "marks"), cx, |_, _| {
            HashSet::<SharedString>::new()
        });
        let p = Palette::current(cx);
        let gap = design::space::scaled(design::space::COMPACT);
        let mut root = div().id(self.id).w_full().flex().items_center().gap(gap);
        let mut actions = div().flex().flex_col().gap(gap);
        let mut panes = vec![];
        for right in [false, true] {
            let items: Vec<_> = self
                .nodes
                .iter()
                .filter(|n| self.selection.contains(&n.key) == right)
                .collect();
            let keys: Vec<_> = items
                .iter()
                .filter(|n| !n.disabled)
                .map(|n| n.key.clone())
                .collect();
            let all = !keys.is_empty() && keys.iter().all(|k| marks.read(cx).contains(k));
            let count = keys.iter().filter(|k| marks.read(cx).contains(*k)).count();
            let toggle = marks.clone();
            let direction = if right { "left" } else { "right" };
            let mut pane = div()
                .id(direction)
                .min_w_0()
                .flex_1()
                .flex()
                .flex_col()
                .h(design::layout::extent(design::layout::TRANSFER_PANE_HEIGHT))
                .overflow_y_scroll()
                .rounded(design::radius::surface())
                .border(design::border_width())
                .border_color(p.stroke)
                .p(gap)
                .child(
                    Checkbox::new("all")
                        .list_row()
                        .small()
                        .checked(all)
                        .indeterminate(count > 0 && !all)
                        .disabled(self.disabled || keys.is_empty())
                        .label(format!("{} / {}", count, keys.len()))
                        .on_change(move |_, w, cx| {
                            toggle.update(cx, |set, _| {
                                for key in &keys {
                                    if all {
                                        set.remove(key);
                                    } else {
                                        set.insert(key.clone());
                                    }
                                }
                            });
                            w.refresh();
                        }),
                );
            let mut picks = vec![];
            for n in items {
                let key = n.key.clone();
                let checked = marks.read(cx).contains(&key);
                if checked && !n.disabled {
                    picks.push(key.clone());
                }
                let picker = marks.clone();
                pane = pane.child(
                    Checkbox::new(key.clone())
                        .list_row()
                        .with_size(self.size)
                        .label(n.label.clone())
                        .disabled(self.disabled || n.disabled)
                        .checked(checked)
                        .on_change(move |v, w, cx| {
                            picker.update(cx, |set, _| {
                                if *v {
                                    set.insert(key.clone());
                                } else {
                                    set.remove(&key);
                                }
                            });
                            w.refresh();
                        }),
                );
            }
            let change = self.change.clone();
            let previous = self.selection.clone();
            let clear = marks.clone();
            actions = actions.child(
                Button::new(("transfer", usize::from(right)))
                    .small()
                    .label(if right { "←" } else { "→" })
                    .disabled(self.disabled || picks.is_empty())
                    .on_click(move |_, w, cx| {
                        let mut next = previous.clone();
                        if right {
                            next.retain(|k| !picks.contains(k));
                        } else {
                            next.extend(picks.iter().cloned());
                        }
                        clear.update(cx, |set, _| set.clear());
                        if let Some(f) = &change {
                            f(&next, w, cx);
                        }
                        w.refresh();
                    }),
            );
            panes.push(pane);
        }
        let right = panes.pop();
        root = root.children(panes).child(actions).children(right);
        root
    }
}
