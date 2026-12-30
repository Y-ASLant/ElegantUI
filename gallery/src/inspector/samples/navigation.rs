use super::*;

pub(in super::super) fn breadcrumb(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Breadcrumb::new("folder")
        .item(BreadcrumbItem::new("root", sample_text!("工作区", "Workspace")).nested(props, 0))
        .item(BreadcrumbItem::new("drafts", sample_text!("草稿", "Draft")).nested(props, 1))
        .configured(props)
        .on_change(|key, w, cx| {
            Toast::new(key.to_string()).show(w, cx);
        })
}
pub(in super::super) fn side_menu(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("side", cx, |_, _| SharedString::from("home"));
    let key = state.read(cx).clone();
    div().h(px(160.)).child(
        Sidebar::new("nav")
            .selected(key)
            .item(SidebarItem::new("home", sample_text!("首页", "Home")))
            .item(SidebarItem::new(
                "settings",
                sample_text!("设置", "Settings"),
            ))
            .configured(props)
            .on_change(move |key, w, cx| {
                state.update(cx, |s, _| *s = key.clone());
                w.refresh();
            }),
    )
}
pub(in super::super) fn tab_bar(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("active", cx, |_, _| 0usize);
    let at = *state.read(cx);
    TabBar::new("tabs")
        .child(Tab::new().label(sample_text!("项目", "Project")))
        .child(Tab::new().label(sample_text!("历史", "History")))
        .selected_index(at)
        .configured(props)
        .on_change(move |v, w, cx| {
            state.update(cx, |s, _| *s = *v);
            w.refresh();
        })
}
pub(in super::super) fn chart(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    div().w_full().h(px(144.)).child(
        Chart::new("week")
            .label(sample_text!("导出数量", "Export count"))
            .data([
                (sample_text!("周一", "Mon"), 18.),
                (sample_text!("周二", "Tue"), 29.),
                (sample_text!("周三", "Wed"), 21.),
            ])
            .configured(props),
    )
}
pub(in super::super) fn separator(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Separator::horizontal()
        .label(sample_text!("更多选项", "More options"))
        .configured(props)
}
pub(in super::super) fn group_box(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    GroupBox::new()
        .title(sample_text!("基本信息", "Basic information"))
        .child(sample_text!("已登录", "Signed in"))
        .configured(props)
}
pub(in super::super) fn status_bar(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    StatusBar::new()
        .left(sample_text!("草稿", "Draft"))
        .right(sample_text!("已连接", "Connected"))
        .configured(props)
}
pub(in super::super) fn setting(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("sync", cx, |_, _| true);
    let enabled = *state.read(cx);
    SettingCard::new("autosave", sample_text!("自动同步", "Auto sync"))
        .icon("RefreshIcon")
        .description(sample_text!("保存时同步设置", "Sync settings on save"))
        .control(
            Switch::new("enabled")
                .checked(enabled)
                .on_change(move |v, w, cx| {
                    state.update(cx, |s, _| *s = *v);
                    w.refresh();
                }),
        )
        .configured(props)
}
pub(in super::super) fn clipboard(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Clipboard::new("copy")
        .value("ElegantUI")
        .label(sample_text!("复制名称", "Copy name"))
        .configured(props)
}
pub(in super::super) fn shimmer_text(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    ShimmerText::new(sample_text!("正在载入工作区", "Loading workspace")).configured(props)
}
pub(in super::super) fn attachment(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Attachment::new("report")
        .label(sample_text!("报告.pdf", "Report.pdf"))
        .description("1.2 MB")
        .configured(props)
}
pub(in super::super) fn message(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Message::new("latest")
        .author(sample_text!("小雅", "Maya"))
        .content(sample_text!("更新已保存", "Update saved"))
        .configured(props)
}
pub(in super::super) fn bubble(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Bubble::new()
        .content(BubbleContent::new().child(sample_text!("可以开始了", "Ready to start")))
        .configured(props)
}
pub(in super::super) fn reorder(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("order", cx, |_, _| {
        Sortable::new([
            sample_text!("标题", "Title"),
            sample_text!("正文", "Body"),
            sample_text!("附注", "Notes"),
        ])
    })
}
pub(in super::super) fn wrap_order(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("tags", cx, |_, _| {
        Sortable::new([
            sample_text!("文档", "Documents"),
            sample_text!("图片", "Pictures"),
            sample_text!("音频", "Audio"),
        ])
        .wrap()
    })
}

pub(in super::super) fn fonts(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let chooser = w.use_keyed_state("fonts", cx, FontChooser::new);
    Dialog::new(sample_text!("选择字体", "Choose font"), move |_, _| {
        chooser.clone()
    })
    .width(px(600.))
    .trigger(Button::new("choose").label(sample_text!("选择字体", "Choose font")))
}
