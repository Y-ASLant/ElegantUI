use super::*;
fn property(label: &'static str, id: &'static str, control: impl IntoElement) -> Div {
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .text_size(ui::design::typography::caption())
                .child(label),
        )
        .child(
            div()
                .debug_selector(move || format!("inspector-{id}"))
                .child(control),
        )
}

impl Inspector {
    pub(super) fn controls(&self, ui: &View, w: &mut Window, cx: &mut Context<View>) -> Div {
        let s = &self.props;
        let mut grid = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_5()
            .gap_y_3()
            .px_4()
            .py_3();
        let select = |key: &'static str,
                      name: &'static str,
                      choices: &[&str],
                      value: usize,
                      apply: fn(&mut Props, usize),
                      cx: &mut Context<View>| {
            property(
                name,
                key,
                ui.select(
                    key,
                    name,
                    choices.iter().map(|v| v.to_string()).collect(),
                    Some(value),
                    false,
                    move |ui, i, w, cx| {
                        update(ui, cx, |p| apply(p, i));
                        if key == "status"
                            && let Some(lab) = ui.model().inspector.as_ref()
                            && lab.props.kind == Pill
                            && !lab.props.custom_label
                        {
                            lab.label.update(cx, |input, cx| {
                                input.set_value(lab.props.text.clone(), w, cx)
                            });
                        }
                    },
                    cx,
                ),
            )
        };
        let dark = ui.palette().dark;
        grid = grid.child(property(
            "全局主题",
            "scheme",
            ui.btn_small(
                "inspector-scheme",
                if dark { "切换浅色" } else { "切换深色" },
                None,
                Tone::Plain,
            )
            .on_click(
                cx.listener(|ui, _, w, cx| super::super::preferences::toggle_theme(ui, w, cx)),
            ),
        ));
        if s.kind.text() {
            grid = grid.child(property(
                "文字",
                "text",
                div().w(px(170.)).child(
                    c::TextField::new(&self.label)
                        .label("预览文字")
                        .clearable(true),
                ),
            ));
        }
        if s.kind != Scenario || self.has_recipe() {
            grid = grid.child(select(
                "size",
                "尺寸",
                &["迷你", "小", "标准", "大"],
                s.size,
                |p, i| p.size = i,
                cx,
            ));
        }
        if s.kind == Button {
            grid = grid
                .child(select(
                    "tone",
                    "样式",
                    &["默认", "强调", "危险", "透明"],
                    s.tone,
                    |p, i| p.tone = i,
                    cx,
                ))
                .child(select(
                    "icon",
                    "图标",
                    &["无", "勾选", "设置", "刷新", "收藏"],
                    s.icon,
                    |p, i| p.icon = i,
                    cx,
                ))
                .child(select(
                    "state",
                    "按钮状态",
                    &["自然", "悬停", "按下", "焦点", "禁用"],
                    s.button_state,
                    |p, i| p.button_state = i,
                    cx,
                ));
        }
        if s.kind.status() {
            grid = grid.child(select(
                "status",
                "状态",
                &["中性", "成功", "警告", "错误", "忙碌"],
                s.color,
                Props::set_status,
                cx,
            ));
        }
        if matches!(s.kind, Rating | Skeleton | Progress | Ring | Badge) {
            let (title, values): (_, &[&str]) = match s.kind {
                Rating => ("评分", &["0", "1", "2", "3", "4", "5"]),
                Skeleton => ("行数", &["1", "2", "3", "4", "5"]),
                _ => ("数值", &["0", "20", "40", "60", "80", "100"]),
            };
            let lines = s.kind == Skeleton;
            grid = grid.child(select(
                "value",
                title,
                values,
                s.value.saturating_sub(usize::from(lines)),
                |p, i| p.value = i + usize::from(p.kind == Skeleton),
                cx,
            ));
        }
        grid = grid
            .child(select(
                "radius",
                "圆角",
                &["0 px", "6 px", "10 px", "14 px", "20 px"],
                s.radius,
                |p, i| p.radius = i,
                cx,
            ))
            .child(select(
                "color",
                "配色",
                &["主题", "海蓝", "竹绿", "紫罗兰", "赤陶", "琥珀"],
                s.paint,
                |p, i| p.paint = i,
                cx,
            ));
        let mut check =
            |key: &'static str, label: &'static str, value: bool, set: fn(&mut Props, bool)| {
                property(
                    label,
                    key,
                    ui.switch(
                        key,
                        label,
                        value,
                        false,
                        move |ui, value, _, cx| update(ui, cx, |p| set(p, value)),
                        w,
                        cx,
                    ),
                )
            };
        if s.kind.disabled() || self.has_recipe() {
            grid = grid.child(check("disabled", "禁用", s.disabled, |s, v| {
                s.disabled = v
            }));
        }
        if s.kind == Input {
            grid = grid.child(check("invalid", "校验失败", s.invalid, |s, v| {
                s.invalid = v
            }));
        }
        if matches!(s.kind, Input | Search) {
            grid = grid.child(check("readonly", "只读", s.readonly, |s, v| {
                s.readonly = v
            }));
        }
        if s.kind == Tag {
            grid = grid.child(check("outline", "仅描边", s.outline, |s, v| {
                s.outline = v
            }));
        }
        if s.kind == Alert {
            grid = grid.child(check("banner", "横幅", s.banner, |s, v| s.banner = v));
        }
        if s.kind == Label {
            grid = grid.child(check("masked", "遮盖文字", s.masked, |s, v| {
                s.masked = v
            }));
        }
        if s.kind == Switch {
            grid = grid.child(check("show-label", "显示状态", s.show_label, |s, v| {
                s.show_label = v
            }));
        }
        if s.kind.toggle() {
            grid = grid.child(check("checked", "选中", s.checked, |s, v| s.checked = v));
        }
        if matches!(s.kind, Button | Progress | Ring | Spinner | Skeleton) {
            grid = grid.child(check("busy", "加载中", s.busy, |s, v| s.busy = v));
        }
        grid = grid
            .child(check("border", "边框", s.border, |s, v| s.border = v))
            .child(check("tint", "强调底色", s.tinted, |s, v| s.tinted = v));
        grid.child(select(
            "width",
            "最大宽度",
            &["自适应", "240 px", "360 px", "480 px"],
            s.width,
            |p, i| p.width = i,
            cx,
        ))
        .child(select(
            "padding",
            "内边距",
            &["0 px", "8 px", "16 px", "24 px"],
            s.padding,
            |p, i| p.padding = i,
            cx,
        ))
        .child(select(
            "align",
            "对齐",
            &["左", "居中", "右"],
            s.align,
            |p, i| p.align = i,
            cx,
        ))
    }
}
