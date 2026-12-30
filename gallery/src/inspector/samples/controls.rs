use super::*;

pub(in super::super) fn interval_input(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("seconds", cx, |w, cx| {
        InputState::new(w, cx).default_value("15")
    });
    let value = state.read(cx).value();
    let error = !value.is_empty() && !matches!(value.parse::<u16>(), Ok(1..=60));
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            TextField::new(&state)
                .label(sample_text!("刷新间隔", "Refresh interval"))
                .prefix(sample_text!("每", "Every"))
                .suffix(sample_text!("分钟", "minutes"))
                .placeholder("1–60")
                .invalid(error)
                .configured(props)
                .on_change(|_, w, _| w.refresh()),
        )
        .when(error, |d| {
            d.child(
                div()
                    .text_color(Palette::current(cx).danger)
                    .child(sample_text!(
                        "请输入 1–60 的整数",
                        "Enter an integer from 1 to 60"
                    )),
            )
        })
}
pub(in super::super) fn sync_switch(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let value = w.use_keyed_state("sync", cx, |_, _| false);
    let checked = *value.read(cx);
    Switch::new("sync-switch")
        .label(sample_text!("自动同步", "Auto sync"))
        .label_side(Side::Right)
        .checked(checked)
        .color(Palette::current(cx).success)
        .configured(props)
        .on_change(move |v, w, cx| {
            value.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
pub(in super::super) fn review_popover(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Popover::new("review")
        .label(sample_text!("查看导出说明", "Export details"))
        .icon("InfoIcon")
        .offset(design::space::RELATED)
        .overlay_closable(false)
        .child(sample_text!(
            "导出会保留原图。按 Esc 关闭说明。",
            "Export keeps the original. Press Esc to close."
        ))
        .configured(props)
}
pub(in super::super) fn button_group(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("align", cx, |_, _| vec![0usize]);
    let selected = state.read(cx).clone();
    ButtonGroup::new("align-buttons")
        .outline()
        .children(
            [
                sample_text!("左对齐", "Align left"),
                sample_text!("居中", "Center"),
                sample_text!("右对齐", "Align right"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, text)| {
                GroupButton::new(i)
                    .label(text)
                    .selected(selected.contains(&i))
                    .aria_selected(selected.contains(&i))
            }),
        )
        .configured(props)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
}
pub(in super::super) fn toggle_button(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("pinned", cx, |_, _| false);
    let checked = *state.read(cx);
    Toggle::new("pin")
        .label(sample_text!("置顶", "Pin"))
        .outline()
        .checked(checked)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
pub(in super::super) fn toggle_group(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("styles", cx, |_, _| vec![true, false, false]);
    let checks = state.read(cx).clone();
    ToggleGroup::new("format")
        .accessibility_label(sample_text!("格式", "Format"))
        .outline()
        .segmented()
        .children(
            [
                sample_text!("粗体", "Bold"),
                sample_text!("斜体", "Italic"),
                sample_text!("下划线", "Underline"),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Toggle::new(i).label(name).checked(checks[i])),
        )
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
pub(in super::super) fn input_group(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("domain", cx, |w, cx| {
        InputState::new(w, cx).default_value("example.org")
    });
    InputGroup::new("url")
        .aria_label(sample_text!("域名", "Domain"))
        .input(InputGroupInput::new(&state).text_left())
        .addon(InputGroupAddon::new("protocol").child(InputGroupText::new().child("https://")))
        .addon(
            InputGroupAddon::new("actions")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(
                    InputGroupButton::new("clear")
                        .label(sample_text!("清空", "Clear"))
                        .on_click(move |_, w, cx| {
                            state.update(cx, |s, cx| {
                                s.set_value("", w, cx);
                                s.focus(w, cx);
                            });
                        }),
                ),
        )
        .configured(props)
}
pub(in super::super) fn otp_input(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("otp", cx, |w, cx| OtpState::new(6, w, cx));
    OtpInput::new(&state)
        .groups(2)
        .configured(props)
        .on_complete(|_, w, cx| {
            Toast::new(sample_text!("已填满六位数字", "All six digits entered")).show(w, cx);
        })
}
pub(in super::super) fn vertical_slider(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let volume = w.use_keyed_state("vertical", cx, |_, _| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(40.)
    });
    div().h(px(112.)).child(
        Slider::new(&volume)
            .label(sample_text!("音量", "Volume"))
            .vertical()
            .reverse()
            .configured(props),
    )
}
pub(in super::super) fn data_grid(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("cells", cx, |w, cx| {
        DataGridState::new(
            [
                sample_text!("项目", "Project"),
                sample_text!("数量", "Quantity"),
            ],
            [
                [sample_text!("画板", "Artboard"), "12"],
                [sample_text!("图标", "Icon"), "32"],
            ],
            w,
            cx,
        )
    });
    div()
        .w_full()
        .h(px(158.))
        .child(DataGrid::new(&state).numeric_columns([1]).configured(props))
}
pub(in super::super) fn date_time_picker(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("date-time", cx, |w, cx| {
        DateTimePicker::state(TimePrecision::Minute, w, cx)
    });
    DateTimePicker::new(&state)
        .placeholder(sample_text!("日期与时间", "Date and time"))
        .clearable(true)
        .configured(props)
}
pub(in super::super) fn masked_input(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("mask", cx, |w, cx| MaskedInput::state("AA-9999", w, cx));
    MaskedInput::new(&state)
        .label(sample_text!("编号", "ID"))
        .configured(props)
}
pub(in super::super) fn number_input(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("amount", cx, |w, cx| {
        NumberInput::state(0.0..=120., 0.25, 2, w, cx).default_value("12.50")
    });
    NumberInput::new(&state)
        .unit("px")
        .label(sample_text!("间距", "Gap"))
        .configured(props)
}
pub(in super::super) fn auto_complete(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let input = w.use_keyed_state("query", cx, InputState::new);
    AutoComplete::new(&input)
        .items(["Fluent", "Fluent Light", "ElegantUI"])
        .configured(props)
}
pub(in super::super) fn file_drop_zone(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("files", cx, |_, _| 0usize);
    let count = *state.read(cx);
    let simulate = state.clone();
    let label = if count == 0 {
        sample_text!("拖入文件或点击模拟添加", "Drop files or click to simulate").to_owned()
    } else {
        local_fmt!(
            "已选择 {count} 项，点击清空",
            "{count} selected. Click to clear."
        )
    };
    FileDropZone::new("drop")
        .label(label)
        .configured(props)
        .on_click(move |_, w, cx| {
            simulate.update(cx, |s, _| *s = usize::from(*s == 0));
            w.refresh();
        })
        .on_change(move |paths, w, cx| {
            state.update(cx, |s, _| *s = paths.len());
            w.refresh();
        })
}
pub(in super::super) fn property_grid(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("properties", cx, |_, _| {
        Property::new(
            "title",
            sample_text!("显示标题", "Show title"),
            PropertyValue::Toggle(true),
        )
    });
    let field = state.read(cx).clone();
    PropertyGrid::new("props")
        .group(sample_text!("卡片属性", "Card properties"), [field])
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
pub(in super::super) fn event_timeline(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("events", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    Timeline::new("history")
        .item(
            TimelineItem::new("build", sample_text!("构建", "Build"))
                .timestamp("09:12")
                .detail(sample_text!("已完成", "Complete")),
        )
        .item(
            TimelineItem::new("ship", sample_text!("发布", "Release"))
                .timestamp("09:15")
                .detail(sample_text!("等待确认", "Awaiting confirmation")),
        )
        .expanded(keys)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
pub(in super::super) fn tour(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("step", cx, |_, _| Option::<usize>::None);
    let stops = w
        .use_keyed_state("targets", cx, |_, _| {
            [
                TourStep::new(
                    sample_text!("第一步", "Step 1"),
                    sample_text!("新建项目", "New project"),
                ),
                TourStep::new(
                    sample_text!("第二步", "Step 2"),
                    sample_text!("添加收藏", "Add favorite"),
                ),
            ]
        })
        .read(cx)
        .clone();
    let step = *state.read(cx);
    let start = state.clone();
    div()
        .flex()
        .gap_3()
        .items_center()
        .child(stops[0].target(sample_text!("新建", "New")))
        .child(
            Button::new("begin")
                .label(sample_text!("引导", "Tour"))
                .configured(props)
                .on_click(move |_, w, cx| {
                    start.update(cx, |s, _| *s = Some(0));
                    w.refresh();
                }),
        )
        .child(stops[1].target(sample_text!("收藏", "Favorite")))
        .child(
            Tour::new("tour")
                .items(stops)
                .current(step)
                .configured(props)
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
}

pub(in super::super) fn tree_select(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    TreeSelect::new("selection")
        .item(
            ChoiceNode::new("project", sample_text!("项目", "Project")).children([
                ChoiceNode::new("a", sample_text!("文档", "Documents")),
                ChoiceNode::new("b", sample_text!("图标", "Icon")),
            ]),
        )
        .selected(keys)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}

pub(in super::super) fn cascader(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    Cascader::new("selection")
        .item(
            ChoiceNode::new("project", sample_text!("项目", "Project")).children([
                ChoiceNode::new("a", sample_text!("文档", "Documents")),
                ChoiceNode::new("b", sample_text!("图标", "Icon")),
            ]),
        )
        .selected(keys)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}

pub(in super::super) fn transfer_list(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("choices", cx, |_, _| Vec::<SharedString>::new());
    let keys = state.read(cx).clone();
    TransferList::new("selection")
        .items([
            ChoiceNode::new("a", sample_text!("文档", "Documents")),
            ChoiceNode::new("b", sample_text!("图标", "Icon")),
        ])
        .selected(keys)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.to_vec());
            w.refresh();
        })
}
