use super::*;

pub(in super::super) fn combobox(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let city = w.use_keyed_state("city", cx, |w, cx| {
        Combobox::state(
            [
                ComboItem::new("bj", sample_text!("北京", "Beijing")),
                ComboItem::new("sh", sample_text!("上海", "Shanghai")),
                ComboItem::new("cd", sample_text!("成都", "Chengdu")),
            ],
            w,
            cx,
        )
    });
    Combobox::new(&city)
        .placeholder(sample_text!("选择城市", "Choose a city"))
        .search_placeholder(sample_text!("搜索城市", "Search cities"))
        .clearable(true)
        .configured(props)
        .on_change(|keys, _, _| println!("{}", local_fmt!("已选择 {keys:?}", "Selected {keys:?}")))
}

pub(in super::super) fn textarea(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let notes = w.use_keyed_state("notes", cx, TextareaState::new);
    div().w_full().h(px(108.)).child(
        Textarea::new(&notes)
            .placeholder(sample_text!("填写说明", "Enter a description"))
            .configured(props),
    )
}

pub(in super::super) fn form(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let name = w.use_keyed_state("project-name", cx, InputState::new);
    let invalid = name.read(cx).value().trim().is_empty();
    let submitted = w.use_keyed_state("submitted", cx, |_, _| false);
    let error = invalid && *submitted.read(cx);
    let field = FormField::new()
        .label(sample_text!("项目名称", "Project name"))
        .required(true)
        .nested(props, 0)
        .when(error, |f| {
            f.error(sample_text!("请输入项目名称", "Enter a project name"))
        })
        .child(
            TextField::new(&name)
                .label(sample_text!("项目名称", "Project name"))
                .invalid(error)
                .on_change(|_, w, _| w.refresh()),
        );
    Form::new("project")
        .child(field)
        .configured(props)
        .on_submit(sample_text!("保存", "Save"), move |w, cx| {
            submitted.update(cx, |flag, _| *flag = true);
            if !name.read(cx).value().trim().is_empty() {
                Toast::new(sample_text!("已保存", "Saved")).show(w, cx);
            }
            w.refresh();
        })
}

pub(in super::super) fn window_dialog(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Dialog::new(sample_text!("保存更改", "Save changes"), |_, _| {
        sample_text!("确认保存当前文档？", "Save the current document?")
    })
    .width(px(360.))
    .configured(props)
    .on_ok(|_, w, cx| {
        Toast::new(sample_text!("已保存", "Saved")).show(w, cx);
        true
    })
    .on_cancel(|_, _, _| true)
    .trigger(Button::new("open").label(sample_text!("保存文档", "Save document")))
}

pub(in super::super) fn virtual_list(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let sizes = w
        .use_keyed_state("sizes", cx, |_, _| {
            std::rc::Rc::new(
                (0..10_000)
                    .map(|i| kit::size(px(0.), px(if i % 5 == 0 { 32. } else { 24. })))
                    .collect::<Vec<_>>(),
            )
        })
        .read(cx)
        .clone();
    div().w_full().h(px(140.)).child(VirtualList::new(
        "records",
        cx.entity(),
        sizes.clone(),
        move |_, i, _, _| {
            div()
                .h(sizes[i].height)
                .child(local_fmt!("记录 {:05}", "Record {:05}", i + 1))
        },
    ))
}

pub(in super::super) fn accordion(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("sections", cx, |_, _| vec![SharedString::from("general")]);
    let expanded = state.read(cx).clone();
    Accordion::new("settings")
        .expanded(expanded)
        .item(
            AccordionItem::new(
                "general",
                sample_text!("常规", "General"),
                sample_text!("应用语言与启动选项", "App language and startup options"),
            )
            .nested(props, 0),
        )
        .item(
            AccordionItem::new(
                "advanced",
                sample_text!("高级", "Advanced"),
                sample_text!("渲染设备与缓存", "Renderer and cache"),
            )
            .nested(props, 1),
        )
        .configured(props)
        .on_change(move |keys, w, cx| {
            state.update(cx, |s, _| *s = keys.to_vec());
            w.refresh();
        })
}

pub(in super::super) fn slider(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let volume = w.use_keyed_state("volume", cx, |_, _| {
        SliderState::new()
            .min(0.)
            .max(100.)
            .step(1.)
            .default_value(50.)
    });
    div().w_full().child(
        Slider::new(&volume)
            .label(sample_text!("音量", "Volume"))
            .configured(props)
            .on_release(|v, _, _| println!("{}", local_fmt!("音量 {v}", "Volume {v}"))),
    )
}

pub(in super::super) fn popover(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Popover::new("details")
        .label(sample_text!("查看提示", "View tip"))
        .child(sample_text!("按 Esc 关闭", "Press Esc to close"))
        .configured(props)
}

pub(in super::super) fn toast(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Toast>();
    Button::new("notify")
        .label(sample_text!("发送通知", "Send notification"))
        .on_click(move |_, w, cx| {
            configure(
                Toast::new(sample_text!("文档已保存", "Document saved"))
                    .title(sample_text!("提示", "Tip")),
            )
            .show(w, cx);
        })
}

pub(in super::super) fn collapsible(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("visibility", cx, |_, _| false);
    let open = *state.read(cx);
    Collapsible::new("details")
        .label(sample_text!("更多信息", "More information"))
        .content(sample_text!("文档大小 12 KB", "File size 12 KB"))
        .open(open)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}

pub(in super::super) fn segments(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("period", cx, |_, _| SharedString::from("week"));
    let selected = state.read(cx).clone();
    Segments::new("scope")
        .items([
            Segment::new("day", sample_text!("日", "Day")),
            Segment::new("week", sample_text!("周", "Week")),
            Segment::new("month", sample_text!("月", "Month")),
        ])
        .selected(selected)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}

pub(in super::super) fn pagination(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("page", cx, |_, _| 1usize);
    let current = *state.read(cx);
    Pagination::new("pages", current, 8)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}

pub(in super::super) fn date(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("date", cx, DatePickerState::new);
    DatePicker::new(&state)
        .placeholder(sample_text!("选择日期", "Choose date"))
        .configured(props)
}
pub(in super::super) fn date_range(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("period", cx, DatePickerState::range);
    DatePicker::new(&state)
        .placeholder(sample_text!("开始与结束日期", "Start and end dates"))
        .configured(props)
}
pub(in super::super) fn color(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("paint", cx, ColorPickerState::new);
    ColorPicker::new(&state)
        .label(sample_text!("强调色", "Accent"))
        .configured(props)
}
pub(in super::super) fn time_field(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("clock", cx, TimeFieldState::new);
    TimeField::new(&state).configured(props)
}
pub(in super::super) fn command(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("commands", cx, CommandState::new);
    Command::new(&state)
        .placeholder(sample_text!("搜索命令", "Find a command"))
        .item(CommandItem::new("new", sample_text!("新建文件", "New file")).nested(props, 0))
        .item(CommandItem::new("save", sample_text!("保存文档", "Save document")).nested(props, 1))
        .height(px(132.))
        .configured(props)
        .on_confirm(|key, w, cx| {
            Toast::new(local_fmt!("执行 {key}", "Run {key}")).show(w, cx);
        })
}
pub(in super::super) fn list_view(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("documents", cx, |w, cx| {
        List::state(
            [
                ListItem::new("doc", sample_text!("季度报告", "Quarterly report")).nested(props, 0),
                ListItem::new("design", sample_text!("组件画廊", "Gallery")).nested(props, 1),
            ],
            w,
            cx,
        )
    });
    div().w_full().h(px(144.)).child(
        List::new(&state)
            .search_placeholder(sample_text!("搜索文档", "Search documents"))
            .configured(props),
    )
}
pub(in super::super) fn editor(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("editor", cx, |w, cx| {
        EditorState::new(w, cx).default_value("fn main() {}")
    });
    div().w_full().h(px(136.)).child(
        Editor::new(&state)
            .label(sample_text!("编辑源码", "Edit source"))
            .configured(props),
    )
}
pub(in super::super) fn stepper(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("quantity", cx, |_, cx| {
        Stepper::new(5, 1..=100, cx).configured(props)
    })
}
pub(in super::super) fn recorder(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("shortcut", cx, |_, cx| {
        ShortcutRecorder::new("Ctrl+Shift+P", cx).configured(props)
    })
}
