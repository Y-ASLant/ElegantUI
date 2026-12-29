use super::*;

pub(in super::super) fn combobox(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let city = w.use_keyed_state("city", cx, |w, cx| {
        Combobox::state(
            [
                ComboItem::new("bj", "北京"),
                ComboItem::new("sh", "上海"),
                ComboItem::new("cd", "成都"),
            ],
            w,
            cx,
        )
    });
    Combobox::new(&city)
        .placeholder("选择城市")
        .search_placeholder("搜索城市")
        .clearable(true)
        .configured(props)
        .on_change(|keys, _, _| println!("已选择 {keys:?}"))
}

pub(in super::super) fn textarea(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let notes = w.use_keyed_state("notes", cx, TextareaState::new);
    div().w_full().h(px(108.)).child(
        Textarea::new(&notes)
            .placeholder("填写说明")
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
        .label("项目名称")
        .required(true)
        .when(error, |f| f.error("请输入项目名称"))
        .child(
            TextField::new(&name)
                .label("项目名称")
                .invalid(error)
                .on_change(|_, w, _| w.refresh()),
        );
    Form::new("project")
        .child(field)
        .configured(props)
        .on_submit("保存", move |w, cx| {
            submitted.update(cx, |flag, _| *flag = true);
            if !name.read(cx).value().trim().is_empty() {
                Toast::new("已保存").show(w, cx);
            }
            w.refresh();
        })
}

pub(in super::super) fn window_dialog(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Dialog::new("保存更改", |_, _| "确认保存当前文档？")
        .width(px(360.))
        .configured(props)
        .on_ok(|_, w, cx| {
            Toast::new("已保存").show(w, cx);
            true
        })
        .on_cancel(|_, _, _| true)
        .trigger(Button::new("open").label("保存文档"))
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
        move |_, i, _, _| div().h(sizes[i].height).child(format!("记录 {:05}", i + 1)),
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
        .item(AccordionItem::new("general", "常规", "应用语言与启动选项"))
        .item(AccordionItem::new("advanced", "高级", "渲染设备与缓存"))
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
            .label("音量")
            .configured(props)
            .on_release(|v, _, _| println!("音量 {v}")),
    )
}

pub(in super::super) fn popover(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Popover::new("details")
        .label("查看提示")
        .child("按 Esc 关闭")
        .configured(props)
}

pub(in super::super) fn toast(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Toast>();
    Button::new("notify")
        .label("发送通知")
        .on_click(move |_, w, cx| {
            configure(Toast::new("文档已保存").title("提示")).show(w, cx);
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
        .label("更多信息")
        .content("文档大小 12 KB")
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
            Segment::new("day", "日"),
            Segment::new("week", "周"),
            Segment::new("month", "月"),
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
        .placeholder("选择日期")
        .configured(props)
}
pub(in super::super) fn date_range(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("period", cx, DatePickerState::range);
    DatePicker::new(&state)
        .placeholder("开始与结束日期")
        .configured(props)
}
pub(in super::super) fn color(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("paint", cx, ColorPickerState::new);
    ColorPicker::new(&state).label("强调色").configured(props)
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
        .placeholder("搜索命令")
        .item(CommandItem::new("new", "新建文件"))
        .item(CommandItem::new("save", "保存文档"))
        .height(px(132.))
        .configured(props)
        .on_confirm(|key, w, cx| {
            Toast::new(format!("执行 {key}")).show(w, cx);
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
                ListItem::new("doc", "季度报告"),
                ListItem::new("design", "组件画廊"),
            ],
            w,
            cx,
        )
    });
    div().w_full().h(px(144.)).child(
        List::new(&state)
            .search_placeholder("搜索文档")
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
    div()
        .w_full()
        .h(px(136.))
        .child(Editor::new(&state).label("编辑源码").configured(props))
}
pub(in super::super) fn stepper(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("quantity", cx, |_, cx| Stepper::new(5, 1..=100, cx))
}
pub(in super::super) fn recorder(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("shortcut", cx, |_, cx| {
        ShortcutRecorder::new("Ctrl+Shift+P", cx)
    })
}
