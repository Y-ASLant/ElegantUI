use super::*;

pub(in super::super) fn breadcrumb(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Breadcrumb::new("folder")
        .item(BreadcrumbItem::new("root", "工作区"))
        .item(BreadcrumbItem::new("drafts", "草稿"))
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
            .item(SidebarItem::new("home", "首页"))
            .item(SidebarItem::new("settings", "设置"))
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
        .child(Tab::new().label("项目"))
        .child(Tab::new().label("历史"))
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
            .label("导出数量")
            .data([("周一", 18.), ("周二", 29.), ("周三", 21.)])
            .configured(props),
    )
}
pub(in super::super) fn separator(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Separator::horizontal().label("更多选项").configured(props)
}
pub(in super::super) fn group_box(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    GroupBox::new()
        .title("基本信息")
        .child("已登录")
        .configured(props)
}
pub(in super::super) fn status_bar(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    StatusBar::new().left("草稿").right("已连接")
}
pub(in super::super) fn setting(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let state = w.use_keyed_state("sync", cx, |_, _| true);
    let enabled = *state.read(cx);
    SettingCard::new("autosave", "自动同步")
        .icon("RefreshIcon")
        .description("保存时同步设置")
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
        .label("复制名称")
        .configured(props)
}
pub(in super::super) fn shimmer_text(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    ShimmerText::new("正在载入工作区").configured(props)
}
pub(in super::super) fn attachment(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Attachment::new("report")
        .label("报告.pdf")
        .description("1.2 MB")
        .configured(props)
}
pub(in super::super) fn message(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    Message::new("latest")
        .author("小雅")
        .content("更新已保存")
        .configured(props)
}
pub(in super::super) fn bubble(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Bubble::new().content(BubbleContent::new().child("可以开始了"))
}
pub(in super::super) fn reorder(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("order", cx, |_, _| Sortable::new(["标题", "正文", "附注"]))
}
pub(in super::super) fn wrap_order(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    w.use_keyed_state("tags", cx, |_, _| {
        Sortable::new(["文档", "图片", "音频"]).wrap()
    })
}

pub(in super::super) fn fonts(
    w: &mut Window,
    cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    let chooser = w.use_keyed_state("fonts", cx, FontChooser::new);
    Dialog::new("选择字体", move |_, _| chooser.clone())
        .width(px(600.))
        .trigger(Button::new("choose").label("选择字体"))
}
