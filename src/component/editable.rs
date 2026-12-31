//! Virtual editable table. A rectangular paste is validated in full before commit.
use super::*;
use crate::design;
use crate::theme;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CellEdit {
    pub row: usize,
    pub column: usize,
    pub value: SharedString,
}

impl CellEdit {
    /// An edit at a zero-based row and column.
    pub fn new(row: usize, column: usize, value: impl Into<SharedString>) -> Self {
        Self {
            row,
            column,
            value: value.into(),
        }
    }
}
type Validator = Rc<dyn Fn(&CellEdit) -> Result<(), SharedString>>;

pub struct DataGridState {
    columns: Arc<[SharedString]>,
    rows: Vec<Vec<SharedString>>,
    focus: FocusHandle,
    cursor: (usize, usize),
    anchor: (usize, usize),
    editor: Entity<InputState>,
    editing: bool,
    error: Option<SharedString>,
    validate: Option<Validator>,
    scroll: UniformListScrollHandle,
}
impl EventEmitter<Vec<CellEdit>> for DataGridState {}
impl Focusable for DataGridState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
impl DataGridState {
    pub fn new<C, R, T>(columns: C, rows: R, w: &mut Window, cx: &mut Context<Self>) -> Self
    where
        C: IntoIterator,
        C::Item: Into<SharedString>,
        R: IntoIterator<Item = T>,
        T: IntoIterator,
        T::Item: Into<SharedString>,
    {
        let columns: Vec<_> = columns.into_iter().map(Into::into).collect();
        let rows = rows
            .into_iter()
            .map(|row| {
                let mut cells: Vec<_> = row.into_iter().map(Into::into).collect();
                cells.resize(columns.len(), SharedString::default());
                cells
            })
            .collect();
        Self {
            columns: columns.into(),
            rows,
            focus: cx.focus_handle().tab_stop(true),
            cursor: (0, 0),
            anchor: (0, 0),
            editor: cx.new(|cx| InputState::new(w, cx)),
            editing: false,
            error: None,
            validate: None,
            scroll: Default::default(),
        }
    }
    pub fn validate(mut self, f: impl Fn(&CellEdit) -> Result<(), SharedString> + 'static) -> Self {
        self.validate = Some(Rc::new(f));
        self
    }
    pub fn cell(&self, row: usize, column: usize) -> Option<&str> {
        Some(self.rows.get(row)?.get(column)?.as_ref())
    }
    pub fn error(&self) -> Option<&SharedString> {
        self.error.as_ref()
    }
    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }
    /// True when the editor still owns an uncommitted value or IME composition.
    pub fn is_editing(&self) -> bool {
        self.editing
    }

    /// Focus a zero-based cell and reveal it, for example after batch validation.
    /// Returns false without changing the selection if the coordinates are invalid
    /// or an editor still owns the draft. Resolve stable row IDs in the host first.
    pub fn focus_cell(
        &mut self,
        row: usize,
        column: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.editing || self.cell(row, column).is_none() {
            return false;
        }
        self.cursor = (row, column);
        self.anchor = self.cursor;
        self.error = None;
        self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        self.focus.focus(w, cx);
        cx.notify();
        true
    }
    fn selected(&self, r: usize, c: usize) -> bool {
        let between = |a: usize, b: usize, i: usize| a.min(b) <= i && i <= a.max(b);
        between(self.anchor.0, self.cursor.0, r) && between(self.anchor.1, self.cursor.1, c)
    }
    pub fn selection_tsv(&self) -> String {
        if self.columns.is_empty() || self.rows.is_empty() {
            return String::new();
        }
        let (r, c) = self.cursor;
        let (a, b) = self.anchor;
        self.rows[a.min(r)..=a.max(r)]
            .iter()
            .map(|row| {
                row[b.min(c)..=b.max(c)]
                    .iter()
                    .map(|v| v.replace(['\t', '\r', '\n'], " "))
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\r\n")
    }
    pub fn paste_tsv(&mut self, text: &str, cx: &mut Context<Self>) -> Result<(), SharedString> {
        let (r, c) = self.cursor;
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let mut edits = Vec::new();
        for (dr, line) in normalized
            .strip_suffix('\n')
            .unwrap_or(&normalized)
            .split('\n')
            .enumerate()
        {
            for (dc, value) in line.split('\t').enumerate() {
                let edit = CellEdit {
                    row: r + dr,
                    column: c + dc,
                    value: value.to_owned().into(),
                };
                let check = if self.cell(edit.row, edit.column).is_none() {
                    Err(crate::i18n::labels().outside_grid.into())
                } else if let Some(f) = &self.validate {
                    f(&edit)
                } else {
                    Ok(())
                };
                if let Err(msg) = check {
                    let message: SharedString =
                        format!("R{} C{} · {msg}", edit.row + 1, edit.column + 1).into();
                    self.error = Some(message.clone());
                    cx.notify();
                    return Err(message);
                }
                if self.cell(edit.row, edit.column) != Some(value) {
                    edits.push(edit);
                }
            }
        }
        self.error = None;
        for edit in &edits {
            self.rows[edit.row][edit.column] = edit.value.clone();
        }
        if !edits.is_empty() {
            cx.emit(edits);
        }
        cx.notify();
        Ok(())
    }
    fn begin(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(value) = self.cell(self.cursor.0, self.cursor.1).map(str::to_owned) else {
            return;
        };
        self.editing = true;
        self.editor.update(cx, |input, cx| {
            input.set_value(value, w, cx);
            input.focus(w, cx);
            input.select_all(w, cx);
        });
        cx.notify();
    }
    fn finish(&mut self, save: bool, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.editing && save {
            let text = self.editor.read(cx).value();
            if self.paste_tsv(&text, cx).is_err() {
                self.editor.read(cx).focus_handle(cx).focus(w, cx);
                return false;
            }
        }
        self.editing = false;
        self.error = None;
        self.focus.focus(w, cx);
        cx.notify();
        true
    }
    fn key(&mut self, e: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.rows.is_empty() || self.columns.is_empty() {
            return;
        }
        let key = e.keystroke.key.as_str();
        let mods = e.keystroke.modifiers;
        let command = mods.control || mods.platform;
        if self.editing {
            if super::field::composing(&self.editor, key, cx) {
                cx.stop_propagation();
                return;
            }
            match key {
                "enter" | "tab" | "escape" => {
                    if self.finish(key != "escape", w, cx) && key == "tab" {
                        // Tab advances in row-major order. At the two ends,
                        // hand focus back to the enclosing form.
                        let (r, c) = self.cursor;
                        let n = self.columns.len();
                        let current = r * n + c;
                        let next = if mods.shift {
                            current.checked_sub(1)
                        } else {
                            Some(current + 1)
                        };
                        let Some(next) = next.filter(|ix| *ix < self.rows.len() * n) else {
                            return;
                        };
                        self.cursor = (next / n, next % n);
                        self.anchor = self.cursor;
                        self.scroll
                            .scroll_to_item(self.cursor.0, ScrollStrategy::Nearest);
                    }
                }
                _ => return,
            }
        } else {
            let (r, c) = self.cursor;
            match key {
                "c" if command => {
                    cx.write_to_clipboard(ClipboardItem::new_string(self.selection_tsv()))
                }
                "v" if command => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                        let _ = self.paste_tsv(&text, cx);
                    }
                }
                "a" if command => {
                    self.anchor = (0, 0);
                    self.cursor = (self.rows.len() - 1, self.columns.len() - 1);
                }
                "enter" | "f2" => self.begin(w, cx),
                "escape" => {
                    self.error = None;
                    self.anchor = self.cursor;
                }
                "up" | "down" | "left" | "right" | "home" | "end" => {
                    self.cursor = match key {
                        "up" => (r.saturating_sub(1), c),
                        "down" => ((r + 1).min(self.rows.len() - 1), c),
                        "left" => (r, c.saturating_sub(1)),
                        "right" => (r, (c + 1).min(self.columns.len() - 1)),
                        "home" => (r, 0),
                        _ => (r, self.columns.len() - 1),
                    };
                    if !mods.shift {
                        self.anchor = self.cursor;
                    }
                    self.scroll
                        .scroll_to_item(self.cursor.0, ScrollStrategy::Nearest);
                }
                _ => return,
            }
        }
        cx.notify();
        cx.stop_propagation();
    }
}

#[derive(IntoElement)]
pub struct DataGrid {
    state: Entity<DataGridState>,
    numeric: Vec<usize>,
    change: Option<Callback<[CellEdit]>>,
    pub(super) size: ControlSize,
    pub(super) disabled: bool,
}
impl DataGrid {
    pub fn new(state: &Entity<DataGridState>) -> Self {
        Self {
            state: state.clone(),
            numeric: Vec::new(),
            change: None,
            size: ControlSize::Medium,
            disabled: false,
        }
    }
    /// Right-align these zero-based columns and their headers with tabular digits.
    /// This only changes presentation. Cell values, editing and TSV remain text.
    pub fn numeric_columns(mut self, columns: impl IntoIterator<Item = usize>) -> Self {
        self.numeric = columns.into_iter().collect();
        self
    }

    pub fn on_change(mut self, f: impl Fn(&[CellEdit], &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for DataGrid {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state;
        let change = self.change;
        watch_event(
            &state,
            "data-grid-change",
            move |edits: &Vec<CellEdit>, w, cx| {
                if let Some(f) = &change {
                    f(edits, w, cx);
                }
            },
            w,
            cx,
        );
        let owner = w.current_view();
        w.use_keyed_state(
            (ElementId::View(state.entity_id()), "grid-watch"),
            cx,
            |_, cx| cx.observe(&state, move |_, _, cx| App::notify(cx, owner)),
        );
        let p = Palette::for_inset(w, cx);
        let disabled = self.disabled;
        let h = height(self.size);
        let handle = state.clone();
        let keyboard = state.clone();
        let s = state.read(cx);
        let total = s.rows.len();
        let inset = design::space::scaled(design::space::RELATED);
        let header = div()
            .id("grid-header")
            .role(Role::Row)
            .h(h)
            .flex()
            .items_center()
            .rounded_t(design::radius::selection())
            .bg(p.layer_strong)
            .border_b_1()
            .border_color(p.stroke)
            .flex_shrink_0()
            .children(s.columns.iter().enumerate().map(|(c, label)| {
                div()
                    .id(("heading", c))
                    .role(Role::ColumnHeader)
                    .aria_column_index(c)
                    .aria_label(label.clone())
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .px(inset)
                    .when(self.numeric.contains(&c), |d| d.justify_end())
                    .text_color(p.muted)
                    .text_size(design::typography::caption())
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(
                        div()
                            .debug_selector(move || format!("edit-header-{c}"))
                            .truncate()
                            .child(label.clone()),
                    )
            }));
        let numeric = self.numeric;
        let list = uniform_list("editing-rows", total, move |range, _, cx| {
            let model = handle.read(cx);
            range
                .map(|r| {
                    div()
                        .id(("row", r))
                        .role(Role::Row)
                        .aria_row_index(r)
                        .h(h)
                        .flex()
                        .w_full()
                        .children(model.rows[r].iter().enumerate().map(|(c, value)| {
                            let entity = handle.clone();
                            let editing = !disabled && model.editing && model.cursor == (r, c);
                            let chosen = model.selected(r, c);
                            let cursor = model.cursor == (r, c);
                            let number = numeric.contains(&c);
                            div()
                                .id(("cell", c))
                                .role(Role::GridCell)
                                .aria_selected(chosen)
                                .debug_selector(move || format!("edit-cell-{r}-{c}"))
                                .aria_column_index(c)
                                .aria_label(format!("{} {}", model.columns[c], value))
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .h(h)
                                .relative()
                                .when(chosen, |d| {
                                    d.bg(p.accent.opacity(design::opacity::SELECTED))
                                })
                                // One owner per divider. The cursor overlays the grid
                                // instead of changing the insets of the selected cell.
                                .child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .when(r + 1 < total, |d| d.border_b_1())
                                        .when(c + 1 < model.columns.len(), |d| d.border_r_1())
                                        .border_color(p.stroke),
                                )
                                .when(cursor && !editing, |d| {
                                    d.child(
                                        div()
                                            .absolute()
                                            .inset_0()
                                            .border_1()
                                            .border_color(p.accent),
                                    )
                                })
                                .when_else(
                                    editing,
                                    |d| d.child(TextField::new(&model.editor).with_size(self.size)),
                                    |d| {
                                        d.px(inset)
                                            .when(number, |d| {
                                                d.justify_end().font_features(theme::tabular())
                                            })
                                            .child(
                                                div()
                                                    .debug_selector(move || {
                                                        format!("edit-value-{r}-{c}")
                                                    })
                                                    .min_w_0()
                                                    .truncate()
                                                    .child(value.clone()),
                                            )
                                            .when(!disabled, |d| {
                                                d.when(!chosen, |d| d.hover(move |d| d.bg(p.hover)))
                                                    .on_click(move |ev, w, cx| {
                                                        entity.update(cx, |grid, cx| {
                                                            let same = grid.cursor == (r, c)
                                                                && grid.focus.is_focused(w);
                                                            if !grid.finish(true, w, cx) {
                                                                return;
                                                            }
                                                            grid.cursor = (r, c);
                                                            if !ev.modifiers().shift {
                                                                grid.anchor = grid.cursor;
                                                            }
                                                            if same && !ev.modifiers().shift {
                                                                grid.begin(w, cx);
                                                            }
                                                        });
                                                    })
                                            })
                                    },
                                )
                        }))
                })
                .collect()
        })
        .size_full()
        .track_scroll(&s.scroll);
        div()
            .id(ElementId::View(state.entity_id()))
            .size_full()
            .flex()
            .flex_col()
            .role(Role::Grid)
            .aria_row_count(total)
            .aria_column_count(s.columns.len())
            .rounded(design::radius::group())
            .border_1()
            .border_color(p.stroke)
            .bg(p.layer)
            .when_else(
                disabled,
                |d| d.opacity(design::opacity::DISABLED),
                |d| {
                    d.track_focus(&s.focus)
                        .tab_stop(true)
                        .focus_visible(move |d| d.shadow(widgets::keyboard_outline(p)))
                        .capture_key_down(move |e, w, cx| {
                            keyboard.update(cx, |grid, cx| grid.key(e, w, cx))
                        })
                },
            )
            .child(header)
            .child(div().flex_1().min_h_0().child(list))
            .when_some(s.error.clone(), |d, msg| {
                d.child(div().px(inset).text_color(p.danger).child(msg))
            })
    }
}
