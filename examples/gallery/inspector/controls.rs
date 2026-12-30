use super::super::locale::tr;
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
            tr("全局主题"),
            "scheme",
            ui.btn_small(
                "inspector-scheme",
                if dark {
                    tr("切换浅色")
                } else {
                    tr("切换深色")
                },
                None,
                Tone::Plain,
            )
            .on_click(
                cx.listener(|ui, _, w, cx| super::super::preferences::toggle_theme(ui, w, cx)),
            ),
        ));
        if s.kind.text() || s.picker() {
            grid = grid.child(property(
                tr("文字"),
                "text",
                div().w(px(170.)).child(
                    c::TextField::new(&self.label)
                        .label(tr("预览文字"))
                        .clearable(true),
                ),
            ));
        }
        if s.kind != Scenario || s.enabled_method("with_size") {
            grid = grid.child(select(
                "size",
                tr("尺寸"),
                &[tr("迷你"), tr("小"), tr("标准"), tr("大")],
                s.size,
                |p, i| p.size = i,
                cx,
            ));
        }
        if s.kind == Button {
            grid = grid
                .child(select(
                    "tone",
                    tr("样式"),
                    &[tr("默认"), tr("强调"), tr("危险"), tr("透明")],
                    s.tone,
                    |p, i| p.tone = i,
                    cx,
                ))
                .child(property(tr("图标"), "icon", self.icon_editor(None, cx)));
        }
        let modes = s.simulations();
        if modes.len() > 1 {
            let id = if s.kind == Button {
                "state"
            } else {
                "preview-mode"
            };
            let options: Vec<_> = modes.iter().map(|mode| mode.title()).collect();
            grid = grid.child(select(
                id,
                tr("预览状态"),
                &options,
                modes
                    .iter()
                    .position(|mode| *mode == s.simulation)
                    .unwrap_or(0),
                |p, i| {
                    if let Some(mode) = p.simulations().get(i) {
                        p.simulation = *mode;
                    }
                },
                cx,
            ));
        }
        if s.kind.status() {
            grid = grid.child(select(
                "status",
                tr("状态"),
                &[tr("中性"), tr("成功"), tr("警告"), tr("错误"), tr("忙碌")],
                s.color,
                Props::set_status,
                cx,
            ));
        }
        if matches!(s.kind, Rating | Skeleton | Progress | Ring | Badge) {
            let (title, values): (_, &[&str]) = match s.kind {
                Rating => (tr("评分"), &["0", "1", "2", "3", "4", "5"]),
                Skeleton => (tr("行数"), &["1", "2", "3", "4", "5"]),
                _ => (tr("数值"), &["0", "20", "40", "60", "80", "100"]),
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
        if s.kind == Button {
            grid = grid
                .child(select(
                    "radius",
                    tr("圆角"),
                    &["0 px", "6 px", "10 px", "14 px", "20 px"],
                    s.radius,
                    |p, i| p.radius = i,
                    cx,
                ))
                .child(property(
                    tr("配色"),
                    "color",
                    self.color_editor(None, w, cx),
                ))
                .when(s.paint.is_some(), |d| {
                    d.child(
                        ui.btn_small("reset-accent", tr("主题"), Some("ResetIcon"), Tone::Ghost)
                            .on_click(
                                cx.listener(|ui, _, _, cx| update(ui, cx, |s| s.paint = None)),
                            ),
                    )
                });
        }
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
        if s.kind.disabled() || s.enabled_method("disabled") {
            grid = grid.child(check("disabled", tr("禁用"), s.disabled, |s, v| {
                s.disabled = v
            }));
        }
        if s.kind == Input {
            grid = grid.child(check("invalid", tr("校验失败"), s.invalid, |s, v| {
                s.invalid = v
            }));
        }
        if matches!(s.kind, Input | Search) {
            grid = grid.child(check("readonly", tr("只读"), s.readonly, |s, v| {
                s.readonly = v
            }));
        }
        if s.kind == Tag {
            grid = grid.child(check("outline", tr("仅描边"), s.outline, |s, v| {
                s.outline = v
            }));
        }
        if s.kind == Alert {
            grid = grid.child(check("banner", tr("横幅"), s.banner, |s, v| s.banner = v));
        }
        if s.kind == Label {
            grid = grid.child(check("masked", tr("遮盖文字"), s.masked, |s, v| {
                s.masked = v
            }));
        }
        if s.kind == Switch {
            grid = grid.child(check(
                "show-label",
                tr("显示状态"),
                s.show_label,
                |s, v| s.show_label = v,
            ));
        }
        if s.kind.toggle() {
            grid = grid.child(check("checked", tr("选中"), s.checked, |s, v| {
                s.checked = v
            }));
        }
        if matches!(s.kind, Button | Progress | Ring | Spinner | Skeleton) {
            grid = grid.child(check("busy", tr("加载中"), s.busy, |s, v| s.busy = v));
        }
        if s.picker() {
            grid = grid
                .child(check("search", tr("搜索"), s.choice.search, |s, v| {
                    s.choice.search = v
                }))
                .child(check(
                    "clear",
                    tr("允许清除"),
                    s.choice.clearable,
                    |s, v| s.choice.clearable = v,
                ))
                .child(check(
                    "variable",
                    tr("动态行高"),
                    s.choice.variable,
                    |s, v| s.choice.variable = v,
                ));
            let choices = &s.choice.options;
            let items = std::iter::once(tr("不选中").to_owned())
                .chain(
                    choices
                        .iter()
                        .filter(|row| !row.disabled)
                        .map(|row| row.label.clone()),
                )
                .collect();
            let at = s
                .choice
                .selected
                .as_ref()
                .and_then(|key| {
                    choices
                        .iter()
                        .filter(|row| !row.disabled)
                        .position(|row| &row.key == key)
                })
                .map_or(0, |i| i + 1);
            grid = grid.child(property(
                tr("选中项"),
                "selected",
                ui.select(
                    "inspector-selection",
                    tr("选中项"),
                    items,
                    Some(at),
                    false,
                    |ui, i, _, cx| {
                        update(ui, cx, |s| {
                            s.choice.selected = i
                                .checked_sub(1)
                                .and_then(|at| {
                                    s.choice.options.iter().filter(|row| !row.disabled).nth(at)
                                })
                                .map(|r| r.key.clone())
                        })
                    },
                    cx,
                ),
            ));
        }
        grid
    }
}

impl Inspector {
    pub(super) fn icon_editor(
        &self,
        key: Option<&'static str>,
        cx: &mut Context<View>,
    ) -> impl IntoElement + use<> {
        let current = match key {
            Some(key) => self.entry_text(key),
            None => ICONS[self.props.icon].to_owned(),
        };
        let first = usize::from(key.is_some());
        let mut picker = c::Select::new("inspector-icon-list")
            .label(tr("图标"))
            .placeholder(tr("选择图标"))
            .search_placeholder(tr("搜索图标名称"))
            .menu_width(px(236.))
            .menu_max_h(px(248.));
        for (index, name) in ICONS.iter().enumerate().skip(first) {
            let label = if index == 0 { tr("无") } else { *name };
            let id = if index == 0 { "none" } else { *name };
            picker = picker.item(id, label);
            if *name == current {
                picker = picker.selected(id);
            }
        }
        picker.on_change(
            cx.listener(move |ui: &mut View, selected: &SharedString, _, cx| {
                if let Some(key) = key {
                    if let Some(lab) = ui.model_mut().inspector.as_mut() {
                        lab.apply_entry(key, selected.as_ref());
                        cx.notify();
                    }
                } else if let Some(index) = ICONS.iter().position(|name| {
                    *name == selected.as_ref() || (name.is_empty() && selected.as_ref() == "none")
                }) {
                    update(ui, cx, |s| s.icon = index);
                }
            }),
        )
    }

    pub(super) fn color_editor(
        &self,
        key: Option<&'static str>,
        w: &mut Window,
        cx: &mut Context<View>,
    ) -> impl IntoElement + use<> {
        let current = match key {
            None => self.props.paint,
            Some(name) => schema::swatch(&self.entry_text(name)),
        }
        .map(|v| Hsla::from(rgb(v)));
        let id = key.unwrap_or("button-accent");
        let picker = w.use_keyed_state((ElementId::from("inspector-color"), id), cx, |w, cx| {
            let state = c::ColorPickerState::new(w, cx);
            if let Some(color) = current {
                state.default_value(color)
            } else {
                state
            }
        });
        if !picker.read(cx).is_open() && picker.read(cx).value() != current {
            picker.update(cx, |state, cx| match current {
                Some(value) => state.set_value(value, w, cx),
                None => state.clear_value(w, cx),
            });
        }
        c::ColorPicker::new(&picker)
            .label(tr("颜色"))
            .placeholder(if key.is_some() {
                tr("默认")
            } else {
                tr("主题")
            })
            .featured_colors(
                PAINTS
                    .into_iter()
                    .map(|color| Hsla::from(rgb(color)))
                    .collect(),
            )
            .on_change(
                cx.listener(move |ui: &mut View, event: &c::ColorPickerEvent, w, cx| {
                    let c::ColorPickerEvent::Change(value) = event;
                    let color = value.map(|color| {
                        let rgba = Rgba::from(color);
                        let channel = |value: f32| (value * 255.).round() as u32;
                        (channel(rgba.r) << 16) | (channel(rgba.g) << 8) | channel(rgba.b)
                    });
                    if let Some(key) = key {
                        if let Some(lab) = ui.model_mut().inspector.as_mut()
                            && lab.method == Some(key)
                        {
                            if let Some(color) = color {
                                let value = format!("#{color:06X}");
                                lab.apply_entry(key, &value);
                                lab.field
                                    .update(cx, |input, cx| input.set_value(value, w, cx));
                            } else {
                                lab.reset_property(key, w, cx);
                            }
                            cx.notify();
                        }
                    } else {
                        update(ui, cx, |s| s.paint = color);
                    }
                }),
            )
    }
}
