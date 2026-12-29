//! Editing is constrained to the typed catalog. The selected method and
//! transient input errors never become part of the exported component.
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
        if self.component_index > 0 {
            for m in &mut fields {
                if m.kind != "event" {
                    m.kind = "template";
                }
            }
        } else if p.picker() {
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
            // Opposite builder methods must not be enabled simultaneously.
            for family in [
                &["vertical", "horizontal"][..],
                &["pill", "outline", "segmented", "underline", "folder"][..],
            ] {
                if family.contains(&key) {
                    s.extra.retain(|name, _| !family.contains(name));
                }
            }
            s.extra.insert(key, raw.to_string());
        } else {
            self.issue = Some(tr("参数值无效，已保留上一次有效的预览和代码"));
            return;
        }
        self.code.take();
        self.record(format!("{key} · 参数变更"));
    }

    fn choose(&mut self, key: &'static str, w: &mut Window, cx: &mut App) {
        self.method = None;
        self.issue = None;
        let value = self.entry_text(key);
        self.field
            .update(cx, |input, cx| input.set_value(value, w, cx));
        self.method = Some(key);
    }

    fn reset_property(&mut self, key: &'static str, w: &mut Window, cx: &mut App) {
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
            .any(|m| m.name == key && m.kind == "quick")
        {
            match key {
                "loading" | "indeterminate" | "running" => s.busy = defaults.busy,
                "with_size" => s.size = defaults.size,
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
                "preview_state" => s.button_state = 0,
                "accent" => s.paint = 0,
                "corner_radius" => s.radius = defaults.radius,
                "show_label" => s.show_label = false,
                "masked" => s.masked = false,
                "outline" => s.outline = false,
                "banner" => s.banner = false,
                "lines" | "value" | "count" => s.value = defaults.value,
                _ => {}
            }
        }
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
                    .child(tr("此组合示例使用演示数据，完整程序需要 showcase 功能。")),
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
                        lab.method = None;
                        if let Some(m) = lab.fields().first() {
                            lab.choose(m.name, w, cx);
                        }
                        cx.notify();
                    }
                },
                cx,
            );
            panel = panel.child(div().px_4().pt_2().child(target));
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
            if options.is_empty() {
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
                let raw = self.entry_text(key);
                let index = options.iter().position(|v| **v == raw);
                row = row.child(ui.select(
                    "config-choice",
                    tr("参数值"),
                    options.iter().map(|v| v.to_string()).collect(),
                    index,
                    false,
                    move |ui, i, _, cx| {
                        if let Some(lab) = ui.model_mut().inspector.as_mut()
                            && let Some(value) = options.get(i)
                        {
                            lab.apply_entry(key, value);
                            cx.notify();
                        }
                    },
                    cx,
                ));
            }
        }
        if current.editable() || current.kind == "quick" {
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
            (true, "search_placeholder") => {
                tr("编辑时自动开启搜索。初始提示为「搜索格式」。").into()
            }
            _ => current.hint(),
        };
        let mut body = div()
            .flex()
            .flex_col()
            .gap_2()
            .p_4()
            .min_w_0()
            .child(row)
            .child(
                div()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .child(format!("{} · {}", self.inspected_type(), current.signature)),
            )
            .child(
                div()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.muted)
                    .child(if super::super::locale::english() {
                        self.entry.display_description()
                    } else {
                        guidance(self.inspected_type())
                    }),
            )
            .child(
                div()
                    .text_size(ui::design::typography::caption())
                    .child(hint),
            );
        let example = current.example(self.inspected_type());
        if !example.is_empty() {
            body = body.child(
                div()
                    .text_size(ui::design::typography::caption())
                    .text_color(p.accent)
                    .child(example),
            );
        }
        if let Some(issue) = self.issue {
            body = body.child(div().text_color(p.danger).child(issue));
        }
        panel.child(body)
    }
}
