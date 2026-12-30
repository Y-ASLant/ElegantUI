//! Editing is constrained to the typed catalog. The selected method and
//! transient input errors never become part of the exported component.
use super::super::locale::english as gallery_english;
use super::super::locale::tr;
use super::schema::Method;
use super::*;

fn rows(text: &str) -> Vec<picker::OptionRow> {
    text.split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|item| {
            let disabled = item.starts_with('!');
            let item = item.strip_prefix('!').unwrap_or(item);
            let (key, label) = item.split_once('=').unwrap_or((item, item));
            picker::OptionRow {
                key: key.trim().into(),
                label: label.trim().into(),
                disabled,
            }
        })
        .collect()
}

fn method_group(method: Method) -> usize {
    match method.kind {
        "event" => 4,
        "alias" => 2,
        "constructor" | "runtime" | "template" => 5,
        _ if matches!(
            method.name,
            "label"
                | "value"
                | "text"
                | "title"
                | "subtitle"
                | "placeholder"
                | "description"
                | "error"
                | "author"
                | "unit"
                | "name"
                | "secondary"
                | "max"
                | "keywords"
                | "message"
                | "count"
                | "items"
                | "item"
                | "item_disabled"
                | "selected"
                | "search_placeholder"
                | "empty_text"
                | "title_prefix"
        ) =>
        {
            1
        }
        _ if matches!(
            method.kind,
            "px" | "tone"
                | "toastkind"
                | "status"
                | "color"
                | "axis"
                | "anchor"
                | "icon"
                | "placement"
                | "side"
        ) || matches!(
            method.name,
            "appearance"
                | "menu_width"
                | "menu_max_h"
                | "bordered"
                | "compact"
                | "outline"
                | "with_size"
                | "variant"
                | "icon"
                | "accent"
                | "loading_icon"
        ) =>
        {
            2
        }
        _ => 3,
    }
}

impl Inspector {
    fn inspected_type(&self) -> &'static str {
        types_for(self.entry.id)
            .get(self.component_index)
            .copied()
            .unwrap_or("")
    }
    fn fields(&self) -> Vec<Method> {
        let p = &self.props;
        let mut fields: Vec<Method> = schema::methods(self.inspected_type())
            .iter()
            .copied()
            .filter(|m| method_group(*m) == self.group)
            .collect();
        if p.picker() {
            for m in &mut fields {
                m.kind = match m.name {
                    "items" => "options",
                    "placeholder" | "search_placeholder" => "text",
                    "menu_width" | "menu_max_h" => "px",
                    _ => m.kind,
                };
            }
        }
        fields
    }

    pub(super) fn entry_text(&self, key: &str) -> String {
        if self.component_index != 0 {
            return self
                .props
                .items
                .get(self.item_index)
                .and_then(|values| values.get(key))
                .cloned()
                .unwrap_or_default();
        }
        let s = &self.props.choice;
        if self.props.picker() {
            match key {
                "items" => {
                    return s
                        .options
                        .iter()
                        .map(|o| {
                            format!("{}{}={}", if o.disabled { "!" } else { "" }, o.key, o.label)
                        })
                        .collect::<Vec<_>>()
                        .join("; ");
                }
                "placeholder" => return s.placeholder.clone(),
                "search_placeholder" => return s.search_hint.clone(),
                "menu_width" => return s.width.to_string(),
                "menu_max_h" => return s.height.to_string(),
                _ => {}
            }
        }
        self.props.extra.get(key).cloned().unwrap_or_default()
    }

    // The first row removes an override. An unset bool is distinct from
    // false, and an enum's own Default variant is a real Rust value.
    fn choice_options(&self, field: Method) -> (Vec<String>, usize) {
        let options = field.choices();
        let raw = self.entry_text(field.name);
        let selected = options.iter().position(|v| **v == raw).map_or(0, |i| i + 1);
        let labels = std::iter::once(tr("沿用示例").to_owned())
            .chain(options.iter().map(|v| v.to_string()))
            .collect();
        (labels, selected)
    }

    pub(super) fn apply_entry(&mut self, key: &'static str, raw: &str) {
        let Some(m) = self.fields().into_iter().find(|m| m.name == key) else {
            return;
        };
        self.issue = None;
        let s = &mut self.props;
        if s.picker() && key == "items" {
            if let Err(e) = s.choice.replace(rows(raw)) {
                self.issue = Some(e);
                return;
            }
        } else if s.picker() && matches!(key, "menu_width" | "menu_max_h") {
            let Some(value) = raw.parse::<usize>().ok().filter(|n| *n <= 1024) else {
                self.issue = Some(tr("输入 0 到 1024 的整数，0 表示跟随默认值"));
                return;
            };
            if key == "menu_width" {
                s.choice.width = value;
            } else {
                s.choice.height = value;
            }
        } else if s.picker() && key == "placeholder" {
            s.choice.placeholder = raw.into();
        } else if s.picker() && key == "search_placeholder" {
            s.choice.search_hint = raw.into();
            s.choice.search = true;
        } else if m.editable() && m.validate(raw) {
            let values = if self.component_index == 0 {
                &mut s.extra
            } else if let Some(values) = s.items.get_mut(self.item_index) {
                values
            } else {
                return;
            };
            // Opposite builder methods must not be enabled simultaneously.
            for family in [
                &["vertical", "horizontal"][..],
                &["items_start", "items_end", "items_center"][..],
                &["label", "label_fn"][..],
                &["description", "description_fn"][..],
                &["pill", "outline", "segmented", "underline", "folder"][..],
            ] {
                if family.contains(&key) {
                    values.retain(|name, _| !family.contains(name));
                }
            }
            values.insert(key, raw.to_string());
            self.refresh_initial_state();
        } else {
            self.issue = Some(tr("参数值无效，已保留上一次有效的预览和代码"));
            return;
        }
        self.code.take();
        self.record(local_fmt!("{key} · 参数变更", "{key} · Parameter changed"));
    }

    // These builders are evaluated when a keyed entity is first constructed.
    // Ordinary property changes leave the user's editing state intact.
    fn refresh_initial_state(&mut self) {
        if matches!(
            self.props.primary(),
            "Stepper" | "ShortcutRecorder" | "Grid"
        ) || (self.props.primary() == "List" && self.component_index > 0)
        {
            self.revision = self.revision.wrapping_add(1);
        }
    }

    fn choose(&mut self, key: &'static str, w: &mut Window, cx: &mut App) {
        self.method = None;
        self.issue = None;
        let value = self.entry_text(key);
        self.field
            .update(cx, |input, cx| input.set_value(value, w, cx));
        self.method = Some(key);
    }

    pub(super) fn reset_property(&mut self, key: &'static str, w: &mut Window, cx: &mut App) {
        if self.component_index != 0 {
            if let Some(values) = self.props.items.get_mut(self.item_index) {
                values.remove(key);
            }
            self.refresh_initial_state();
            self.code.take();
            self.choose(key, w, cx);
            return;
        }
        let defaults = Props::initial(self.entry);
        let s = &mut self.props;
        if let Some(value) = defaults.extra.get(key) {
            s.extra.insert(key, value.clone());
        } else {
            s.extra.remove(key);
        }
        let d = defaults.choice;
        if s.picker() {
            match key {
                "items" | "item" | "item_disabled" => {
                    let _ = s.choice.replace(d.options);
                }
                "selected" => {
                    s.choice.selected = d
                        .selected
                        .filter(|k| s.choice.options.iter().any(|o| &o.key == k && !o.disabled))
                }
                "placeholder" => s.choice.placeholder = d.placeholder,
                "search_placeholder" => {
                    s.choice.search_hint = d.search_hint;
                    s.choice.search = d.search;
                }
                "menu_width" => s.choice.width = d.width,
                "menu_max_h" => s.choice.height = d.height,
                "variable_item_height" => s.choice.variable = d.variable,
                "cleanable" => s.choice.clearable = d.clearable,
                _ => {}
            }
        }
        if schema::methods(s.primary())
            .iter()
            .any(|m| m.name == key && matches!(m.kind, "quick" | "alias"))
        {
            match key {
                "loading" | "indeterminate" | "running" => s.busy = defaults.busy,
                "with_size" | "xsmall" | "small" | "large" => s.size = defaults.size,
                "disabled" => s.disabled = defaults.disabled,
                "label" | "placeholder" | "name" | "title" if !s.picker() || key == "label" => {
                    s.text = defaults.text;
                    s.custom_label = false;
                    self.label
                        .update(cx, |input, cx| input.set_value(s.text.clone(), w, cx));
                }
                "checked" => s.checked = defaults.checked,
                "readonly" => s.readonly = defaults.readonly,
                "invalid" => s.invalid = defaults.invalid,
                "variant" if s.kind == Button => s.tone = defaults.tone,
                "variant" => s.set_status(defaults.color),
                "icon" => s.icon = defaults.icon,
                "preview_state" => s.simulation = Simulation::Natural,
                "accent" => s.paint = None,
                "corner_radius" => s.radius = defaults.radius,
                "show_label" => s.show_label = false,
                "masked" => s.masked = false,
                "outline" => s.outline = false,
                "banner" => s.banner = false,
                "lines" | "value" | "count" => s.value = defaults.value,
                _ => {}
            }
        }
        self.refresh_initial_state();
        self.code.take();
        self.choose(key, w, cx);
    }
}

impl Inspector {
    fn layout_controls(&self, ui: &View, cx: &mut Context<View>) -> Div {
        let s = &self.props;
        let mut layout = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .px_4()
            .py_3();
        for (id, label, choices, at) in [
            (
                "width",
                tr("最大宽度"),
                &[tr("自适应"), "240 px", "360 px", "480 px"][..],
                s.width,
            ),
            (
                "padding",
                tr("内边距"),
                &["0 px", "8 px", "16 px", "24 px"][..],
                s.padding,
            ),
            (
                "align",
                tr("对齐"),
                &[tr("左"), tr("居中"), tr("右")][..],
                s.align,
            ),
        ] {
            layout = layout.child(ui.select(
                id,
                label,
                choices.iter().map(|t| t.to_string()).collect(),
                Some(at),
                false,
                move |ui, i, _, cx| {
                    update(ui, cx, |s| match id {
                        "width" => s.width = i,
                        "padding" => s.padding = i,
                        _ => s.align = i,
                    });
                },
                cx,
            ));
        }
        for (id, label, on) in [
            ("border", tr("边框"), s.border),
            ("tint", tr("强调底色"), s.tinted),
        ] {
            layout = layout.child(
                ui.btn_small(id, label, None, if on { Tone::Accent } else { Tone::Plain })
                    .on_click(cx.listener(move |ui, _, _, cx| {
                        update(ui, cx, |s| {
                            if id == "border" {
                                s.border = !s.border
                            } else {
                                s.tinted = !s.tinted
                            }
                        })
                    })),
            );
        }
        layout.child(
            ui.btn_small(
                "restore-layout",
                tr("重置布局"),
                Some("ResetIcon"),
                Tone::Ghost,
            )
            .on_click(cx.listener(|ui, _, _, cx| {
                update(ui, cx, |s| {
                    s.width = 0;
                    s.padding = 1;
                    s.align = 1;
                    s.border = false;
                    s.tinted = false;
                })
            })),
        )
    }

    #[cfg(feature = "ui-tests")]
    pub(in super::super) fn show_method(
        &mut self,
        ty: &str,
        key: &'static str,
        w: &mut Window,
        cx: &mut App,
    ) -> bool {
        let Some(index) = types_for(self.entry.id).iter().position(|name| *name == ty) else {
            return false;
        };
        let Some(&field) = schema::methods(ty).iter().find(|method| method.name == key) else {
            return false;
        };
        self.component_index = index;
        self.item_index = 0;
        self.group = method_group(field);
        self.choose(key, w, cx);
        true
    }

    pub(super) fn panel_body(&self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> Div {
        let p = ui.palette();
        let mut tabs = div()
            .px_4()
            .pt_2()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1();
        for (index, name) in [
            tr("常用"),
            tr("基础"),
            tr("外观"),
            tr("行为"),
            tr("事件"),
            tr("代码接口"),
            tr("外层布局"),
            tr("选项"),
        ]
        .into_iter()
        .enumerate()
        {
            if (self.props.primary().is_empty() && index != 0 && index != 6)
                || (index == 7 && !self.props.picker())
            {
                continue;
            }
            tabs = tabs.child(
                ui.btn_small(
                    format!("config-tab-{index}"),
                    name,
                    None,
                    if index == self.group {
                        Tone::Accent
                    } else {
                        Tone::Ghost
                    },
                )
                .on_click(cx.listener(move |ui: &mut View, _, w, cx| {
                    ui.close_select();
                    if let Some(lab) = ui.model_mut().inspector.as_mut() {
                        lab.group = index;
                        lab.method = None;
                        lab.issue = None;
                        if let Some(m) = lab.fields().first().copied() {
                            lab.choose(m.name, w, cx);
                        }
                        cx.notify();
                    }
                })),
            );
        }
        let mut panel = div().flex().flex_col().min_w_0().child(tabs);
        if !self.props.standalone() {
            panel = panel.child(
                div()
                    .px_4()
                    .pt_2()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .child(tr(
                        "此组合示例依赖本地 Gallery，请使用源码仓库中的 gallery 目录。",
                    )),
            );
        }
        if self.group == 0 {
            return panel.child(self.controls(ui, w, cx));
        }
        if self.group == 7 {
            return panel.child(self.option_rows(ui, w, cx));
        }
        if self.group == 6 {
            return panel
                .child(
                    div()
                        .px_4()
                        .pt_2()
                        .child(tr("外层容器仅用于预览和完整程序，复制组件代码时忽略。")),
                )
                .child(self.layout_controls(ui, cx));
        }
        let types = types_for(self.entry.id);
        if types.len() > 1 {
            let target = ui.select(
                "config-type",
                tr("配置类型"),
                types.iter().map(|s| (*s).to_string()).collect(),
                Some(self.component_index),
                false,
                |ui, index, w, cx| {
                    if let Some(lab) = ui.model_mut().inspector.as_mut() {
                        lab.component_index = index;
                        lab.item_index = 0;
                        lab.method = None;
                        lab.issue = None;
                        if let Some(m) = lab.fields().first() {
                            lab.choose(m.name, w, cx);
                        }
                        cx.notify();
                    }
                },
                cx,
            );
            let mut bar = div()
                .px_4()
                .pt_2()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(target);
            let keys = child_slots(self.entry.id);
            if self.component_index > 0 && keys.len() > 1 {
                bar = bar.child(
                    ui.select(
                        "config-child",
                        tr("子项"),
                        keys.iter()
                            .enumerate()
                            .map(|(i, key)| format!("{} · {key}", i + 1))
                            .collect(),
                        Some(self.item_index),
                        false,
                        move |ui, index, w, cx| {
                            if let Some(lab) = ui.model_mut().inspector.as_mut()
                                && index < keys.len()
                            {
                                lab.item_index = index;
                                if let Some(method) = lab.method {
                                    lab.choose(method, w, cx);
                                }
                                cx.notify();
                            }
                        },
                        cx,
                    ),
                );
            }
            panel = panel.child(bar);
        }
        let methods = self.fields();
        let Some(current) = methods
            .iter()
            .find(|m| Some(m.name) == self.method)
            .or_else(|| methods.first())
            .copied()
        else {
            return panel.child(
                div()
                    .p_4()
                    .text_color(p.muted)
                    .child(tr("当前类型在此分组没有独立参数。")),
            );
        };
        let at = methods.iter().position(|m| m.name == current.name);
        let mut row = div().flex().flex_wrap().gap_2().items_center();
        let names = methods.iter().map(|m| m.caption()).collect();
        row = row.child(ui.select(
            "config-method",
            tr("API 参数"),
            names,
            at,
            false,
            move |ui, i, w, cx| {
                if let Some(lab) = ui.model_mut().inspector.as_mut()
                    && let Some(m) = methods.get(i)
                {
                    lab.choose(m.name, w, cx);
                    cx.notify();
                }
            },
            cx,
        ));
        let key = current.name;
        if current.editable() {
            let options = current.choices();
            if current.kind == "icon" {
                row = row.child(self.icon_editor(Some(key), cx));
            } else if options.is_empty() {
                if current.kind == "color" {
                    row = row.child(self.color_editor(Some(key), w, cx));
                }
                row = row.child(
                    div()
                        .min_w(px(138.))
                        .flex_1()
                        .debug_selector(|| "config-value".into())
                        .child(
                            c::TextField::new(&self.field)
                                .label(key)
                                .placeholder(tr("输入参数值"))
                                .invalid(self.issue.is_some()),
                        ),
                );
            } else {
                let (labels, index) = self.choice_options(current);
                row = row.child(ui.select(
                    "config-choice",
                    tr("参数值"),
                    labels,
                    Some(index),
                    false,
                    move |ui, i, w, cx| {
                        if let Some(lab) = ui.model_mut().inspector.as_mut() {
                            if i == 0 {
                                lab.reset_property(key, w, cx);
                            } else if let Some(value) = options.get(i - 1) {
                                lab.apply_entry(key, value);
                            }
                            cx.notify();
                        }
                    },
                    cx,
                ));
            }
        }
        if matches!(current.kind, "quick" | "alias") {
            row = row.child(
                ui.btn_small(
                    "jump-editor",
                    if self.props.picker() && matches!(key, "item" | "item_disabled") {
                        tr("编辑选项")
                    } else {
                        tr("编辑常用属性")
                    },
                    None,
                    Tone::Plain,
                )
                .on_click(cx.listener(move |ui: &mut View, _, _, cx| {
                    if let Some(lab) = ui.model_mut().inspector.as_mut() {
                        lab.group = if lab.props.picker() && matches!(key, "item" | "item_disabled")
                        {
                            7
                        } else {
                            0
                        };
                        lab.issue = None;
                        lab.method = None;
                        cx.notify();
                    }
                })),
            );
        }
        if current.editable() || matches!(current.kind, "quick" | "alias") {
            row = row.child(
                ui.btn_small("reset-one", tr("重置此项"), Some("ResetIcon"), Tone::Ghost)
                    .on_click(cx.listener(move |ui: &mut View, _, w, cx| {
                        if let Some(lab) = ui.model_mut().inspector.as_mut() {
                            lab.reset_property(key, w, cx);
                            cx.notify();
                        }
                    })),
            );
        }
        let hint = match (self.props.picker(), key) {
            (true, "items") => {
                tr("用分号分隔键=名称，键前加 ! 禁用。例：png=PNG 图像; !svg=SVG 矢量图").to_owned()
            }
            (true, "menu_width" | "menu_max_h") => tr("0 跟随默认值，预览范围 1–1024 px").into(),
            (true, "search_placeholder") => tr("编辑时自动开启搜索。").into(),
            _ => current.usage(self.inspected_type()),
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .min_w_0()
            .child(row)
            .child(self.method_details(current, self.inspected_type(), ui, cx))
            .child(
                div()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .child(guidance(
                        self.inspected_type(),
                        super::super::locale::english(),
                    )),
            )
            .child(
                div()
                    .text_size(ui::design::typography::caption())
                    .child(hint),
            );
        if let Some(issue) = self.issue {
            body = body.child(div().text_color(p.danger).child(issue));
        }
        panel.child(body)
    }
}

#[cfg(all(test, feature = "ui-tests"))]
mod tests {
    use super::super::super::{gallery, open};
    use super::{ENTRIES, kit, ui};

    #[test]
    fn inspector_child_resets_and_validation_do_not_change_siblings_or_parent() {
        let mut app = kit::TestAppContext::single();
        app.update(ui::init);
        let (view, cx) = app.add_window_view(gallery);
        cx.update(|w, cx| {
            view.update(cx, |ui, cx| {
                let entry = ENTRIES.iter().find(|e| e.id == "command").unwrap();
                open(ui, entry, w, cx);
                super::super::toggle(ui, entry, w, cx);
                let lab = ui.model_mut().inspector.as_mut().unwrap();
                let initial = lab.code();
                lab.group = 1;
                lab.apply_entry("placeholder", "Find a project");
                let parent = lab.code();
                assert_ne!(parent, initial);
                lab.component_index = 1;
                lab.item_index = 1;
                lab.apply_entry("label", "Only item 2");
                let second = lab.code();
                assert_eq!(second.matches("Only item 2").count(), 1);
                assert!(second.contains("Find a project"));
                lab.item_index = 0;
                assert_eq!(lab.entry_text("label"), "");
                lab.apply_entry("label", "Only item 1");
                assert!(lab.code().contains("Only item 1") && lab.code().contains("Only item 2"));
                lab.reset_property("label", w, cx);
                assert_eq!(lab.code(), second);
                lab.item_index = 1;
                lab.group = 3;
                let field = lab
                    .fields()
                    .into_iter()
                    .find(|m| m.name == "disabled")
                    .unwrap();
                let (labels, selected) = lab.choice_options(field);
                assert_eq!(selected, 0);
                assert!(!labels[selected].is_empty());
                lab.apply_entry("disabled", "false");
                assert_eq!(lab.choice_options(field).1, 1);
                assert!(lab.code().contains(".disabled(false)"));
                lab.apply_entry("disabled", "true");
                assert_eq!(lab.choice_options(field).1, 2);
                let disabled = lab.code();
                assert_eq!(disabled.matches(".disabled(true)").count(), 1);
                assert!(!lab.props.disabled);
                lab.apply_entry("disabled", "yes");
                assert!(lab.issue.is_some());
                assert_eq!(lab.code(), disabled);
                lab.reset_property("disabled", w, cx);
                assert!(lab.issue.is_none());
                assert_eq!(lab.choice_options(field).1, 0);
                assert_eq!(lab.code(), second);
                lab.group = 1;
                lab.reset_property("label", w, cx);
                assert_eq!(lab.code(), parent);
                lab.component_index = 0;
                lab.reset_property("placeholder", w, cx);
                assert_eq!(lab.code(), initial);
            })
        });
    }
}
