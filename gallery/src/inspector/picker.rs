use super::super::locale::english as gallery_english;
use super::super::locale::tr;
use super::*;

#[derive(Clone, PartialEq)]
pub(super) struct OptionRow {
    pub(super) key: String,
    pub(super) label: String,
    pub(super) disabled: bool,
}

#[derive(Clone)]
pub(super) struct Choice {
    pub(super) options: Vec<OptionRow>,
    pub(super) selected: Option<String>,
    pub(super) search: bool,
    pub(super) clearable: bool,
    pub(super) variable: bool,
    pub(super) width: usize,
    pub(super) height: usize,
    pub(super) placeholder: String,
    pub(super) search_hint: String,
}

impl Choice {
    pub(super) fn new(id: &str) -> Self {
        let format = id == "format_select";
        Self {
            options: [
                ("png", tr("PNG 图像")),
                ("jpeg", tr("JPEG 图像")),
                ("svg", tr("SVG 矢量图")),
                ("pdf", tr("PDF 文档")),
            ]
            .into_iter()
            .map(|(key, label)| OptionRow {
                key: key.into(),
                label: label.into(),
                disabled: false,
            })
            .collect(),
            selected: Some(if format { "png" } else { "jpeg" }.into()),
            search: format,
            clearable: false,
            variable: false,
            width: if format { 208 } else { 0 },
            height: if format { 128 } else { 0 },
            placeholder: tr("请选择格式").into(),
            search_hint: tr("搜索格式").into(),
        }
    }

    pub(super) fn replace(&mut self, next: Vec<OptionRow>) -> Result<(), &'static str> {
        let mut seen = std::collections::HashSet::new();
        for item in &next {
            if item.label.trim().is_empty() || item.key.trim().is_empty() {
                return Err(tr("选项键和名称不能为空"));
            }
            if !seen.insert(&item.key) {
                return Err(tr("选项键不能重复"));
            }
        }
        if !next
            .iter()
            .any(|row| !row.disabled && Some(&row.key) == self.selected.as_ref())
        {
            self.selected = None;
        }
        self.options = next;
        Ok(())
    }
}

impl Props {
    pub(super) fn picker(&self) -> bool {
        matches!(
            self.id,
            "select" | "keyed" | "format_select" | "compact" | "overridden" | "relisted"
        )
    }

    pub(super) fn preview_select(&self, cx: &mut Context<View>) -> AnyElement {
        let s = &self.choice;
        let mut field = c::Select::new("live-format")
            .label(self.text.clone())
            .placeholder(s.placeholder.clone())
            .when_some(s.selected.clone(), |c, key| c.selected(key))
            .when(s.search, |c| c.search_placeholder(s.search_hint.clone()))
            .cleanable(s.clearable)
            .variable_item_height(s.variable)
            .when(s.width > 0, |c| c.menu_width(px(s.width as f32)))
            .when(s.height > 0, |c| c.menu_max_h(px(s.height as f32)))
            .configured(self);
        for row in &s.options {
            field = field.item_disabled(row.key.clone(), row.label.clone(), row.disabled);
        }
        field
            .when(s.clearable, |c| {
                c.on_clear(cx.listener(|ui, _, _, cx| {
                    update(ui, cx, |s| s.choice.selected = None);
                    events::log(ui, "on_clear()", cx);
                }))
            })
            .on_open_change(cx.listener(|ui, v: &bool, _, cx| {
                events::log(ui, format_args!("on_open_change({v})"), cx);
            }))
            .on_change(cx.listener(|ui, key: &SharedString, _, cx| {
                update(ui, cx, |s| s.choice.selected = Some(key.to_string()));
                events::log(ui, format_args!("on_change({key})"), cx);
            }))
            .into_any_element()
    }

    pub(super) fn select_source(&self) -> String {
        use std::fmt::Write as _;
        let s = &self.choice;
        let initial = s.selected.as_ref().map_or("None".to_owned(), |k| {
            format!("Some(SharedString::from({k:?}))")
        });
        let mut code = format!(
            r#"pub fn sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {{
    let state = w.use_keyed_state("format-value", cx, |_, _| {initial});
    field(state, cx)
}}

/// Reuse this picker with an entity owned by the surrounding form.
pub fn field(state: Entity<Option<SharedString>>, cx: &App) -> Select {{
    let selected = state.read(cx).clone();
    Select::new("format")
        .label({:?})
        .placeholder({:?})
        .when_some(selected, |c, key| c.selected(key))"#,
            self.text, s.placeholder
        );
        for row in &s.options {
            if row.disabled {
                write!(
                    code,
                    "\n        .item_disabled({:?}, {:?}, true)",
                    row.key, row.label
                )
                .unwrap();
            } else {
                write!(code, "\n        .item({:?}, {:?})", row.key, row.label).unwrap();
            }
        }
        if s.search {
            write!(code, "\n        .search_placeholder({:?})", s.search_hint).unwrap();
        }
        if s.width > 0 {
            write!(code, "\n        .menu_width(px({}.0))", s.width).unwrap();
        }
        if s.height > 0 {
            write!(code, "\n        .menu_max_h(px({}.0))", s.height).unwrap();
        }
        write!(
            code,
            "\n        .variable_item_height({})\n        .cleanable({})",
            s.variable, s.clearable
        )
        .unwrap();
        code.push_str(&self.config_chain());
        if s.clearable {
            code.push_str(
                r#"
        .on_clear({
            let state = state.clone();
            move |_, w, cx| {
                state.update(cx, |value, _| *value = None);
                w.refresh();
            }
        })"#,
            );
        }
        code.push_str(
            r#"
        .on_change(move |key, w, cx| {
            state.update(cx, |value, _| *value = Some(key.clone()));
            w.refresh();
        })
}
"#,
        );
        code
    }
}

impl Inspector {
    pub(super) fn option_rows(&self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> Div {
        let p = ui.palette();
        let s = &self.props.choice;
        let revision = self.revision;
        let mut rows = div().flex().flex_col().p_4().gap_2().child(
            div()
                .text_color(p.muted)
                .text_size(ui::design::typography::caption())
                .child(tr(
                    "稳定键用于保存选择。编辑名称、重排或禁用选项后，预览和代码同步更新。",
                )),
        );
        for (i, item) in s.options.iter().enumerate() {
            let field = |index: usize,
                         title: &'static str,
                         value: &str,
                         w: &mut Window,
                         cx: &mut Context<View>| {
                let input = w.use_keyed_state(
                    SharedString::from(format!("option-{revision}-{index}-{i}")),
                    cx,
                    |w, cx| InputState::new(w, cx).default_value(value.to_owned()),
                );
                c::TextField::new(&input)
                    .label(title)
                    .placeholder(title)
                    .small()
                    .on_change(cx.listener(move |ui: &mut View, v: &SharedString, _, cx| {
                        if let Some(lab) = ui.model_mut().inspector.as_mut()
                            && lab.revision == revision
                        {
                            let mut draft = lab.props.choice.options.clone();
                            if let Some(row) = draft.get_mut(i) {
                                let mut selected = lab.props.choice.selected.clone();
                                if index == 0 {
                                    if selected.as_deref() == Some(row.key.as_str()) {
                                        selected = Some(v.to_string());
                                    }
                                    row.key = v.to_string();
                                } else {
                                    row.label = v.to_string();
                                }
                                if v.contains(';')
                                    || (index == 0 && (v.contains('=') || v.starts_with('!')))
                                {
                                    lab.issue =
                                        Some(tr("分号用于分隔选项，键不能包含等号或以 ! 开头"));
                                } else {
                                    let result = lab.props.choice.replace(draft);
                                    lab.issue = result.err();
                                    if lab.issue.is_none() {
                                        lab.props.choice.selected = selected;
                                        lab.code.take();
                                        lab.record(tr("选项变更"));
                                    }
                                }
                            }
                            cx.notify();
                        }
                    }))
            };
            let key = field(0, tr("选项键"), &item.key, w, cx);
            let name = field(1, tr("显示名称"), &item.label, w, cx);
            let selected = s.selected.as_deref() == Some(item.key.as_str());
            let row = div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(div().w(px(102.)).child(key))
                .child(div().flex_1().min_w_0().child(name))
                .child(
                    ui.btn_small(
                        format!("choice-select-{i}"),
                        if selected {
                            tr("已选中")
                        } else {
                            tr("设为选中")
                        },
                        None,
                        if selected { Tone::Accent } else { Tone::Plain },
                    )
                    .disabled(item.disabled)
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        update(ui, cx, |s| {
                            s.choice.selected = s.choice.options.get(i).and_then(|item| {
                                (!item.disabled && !selected).then(|| item.key.clone())
                            });
                        })
                    })),
                )
                .child(
                    ui.btn_small(
                        format!("choice-disable-{i}"),
                        if item.disabled {
                            tr("启用")
                        } else {
                            tr("禁用")
                        },
                        None,
                        Tone::Ghost,
                    )
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        update(ui, cx, |s| {
                            if let Some(item) = s.choice.options.get_mut(i) {
                                item.disabled = !item.disabled;
                                if item.disabled && s.choice.selected.as_deref() == Some(&item.key)
                                {
                                    s.choice.selected = None;
                                }
                            }
                        })
                    })),
                )
                .child(
                    ui.btn_small(format!("choice-up-{i}"), tr("上移"), None, Tone::Ghost)
                        .disabled(i == 0)
                        .on_click(cx.listener(move |ui: &mut View, _, _, cx| {
                            if let Some(lab) = ui.model_mut().inspector.as_mut()
                                && i > 0
                                && i < lab.props.choice.options.len()
                            {
                                lab.props.choice.options.swap(i, i - 1);
                                lab.revision += 1;
                                lab.code.take();
                                lab.issue = None;
                                cx.notify();
                            }
                        })),
                )
                .child(
                    ui.btn_small(format!("choice-del-{i}"), tr("删除"), None, Tone::Ghost)
                        .on_click(cx.listener(move |ui: &mut View, _, _, cx| {
                            if let Some(lab) = ui.model_mut().inspector.as_mut()
                                && i < lab.props.choice.options.len()
                            {
                                let old = lab.props.choice.options.remove(i);
                                if lab.props.choice.selected.as_deref() == Some(&old.key) {
                                    lab.props.choice.selected = None;
                                }
                                lab.revision += 1;
                                lab.code.take();
                                lab.issue = None;
                                cx.notify();
                            }
                        })),
                );
            rows = rows.child(row);
        }
        rows = rows.child(
            div()
                .flex()
                .gap_2()
                .child(
                    ui.btn_small("choice-new", tr("添加选项"), Some("PlusIcon"), Tone::Plain)
                        .on_click(cx.listener(|ui, _, _, cx| {
                            update(ui, cx, |s| {
                                let mut i = s.choice.options.len() + 1;
                                while s
                                    .choice
                                    .options
                                    .iter()
                                    .any(|row| row.key == format!("item{i}"))
                                {
                                    i += 1;
                                }
                                s.choice.options.push(OptionRow {
                                    key: format!("item{i}"),
                                    label: local_fmt!("选项 {i}", "Option {i}"),
                                    disabled: false,
                                });
                            })
                        })),
                )
                .child(
                    ui.btn_small(
                        "choice-reset",
                        tr("恢复选项"),
                        Some("ResetIcon"),
                        Tone::Ghost,
                    )
                    .on_click(cx.listener(|ui: &mut View, _, _, cx| {
                        if let Some(lab) = ui.model_mut().inspector.as_mut() {
                            let initial = Choice::new(lab.entry.id);
                            lab.props.choice.options = initial.options;
                            lab.props.choice.selected = initial.selected;
                            lab.revision += 1;
                            lab.code.take();
                            lab.issue = None;
                            cx.notify();
                        }
                    })),
                ),
        );
        if let Some(issue) = self.issue {
            rows = rows.child(div().text_color(p.danger).child(issue));
        }
        rows
    }
}
