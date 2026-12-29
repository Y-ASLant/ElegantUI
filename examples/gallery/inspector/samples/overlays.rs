use super::*;

pub(in super::super) fn notification(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Notification>();
    Button::new("notify")
        .label("推送通知")
        .on_click(move |_, w, cx| {
            w.push_notification(
                configure(Notification::success("同步完成").title("工作区")),
                cx,
            );
        })
}
pub(in super::super) fn live_region(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let count = w.use_keyed_state("notices", cx, |_, _| 0usize);
    let label = format!("共 {} 条提醒", count.read(cx));
    div()
        .flex()
        .gap_2()
        .child(Button::new("add").label("新增").on_click(move |_, w, cx| {
            count.update(cx, |n, _| *n += 1);
            w.refresh();
        }))
        .child(LiveRegion::new("updates", label).configured(props))
}
pub(in super::super) fn rich_tooltip(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    kit::base::Button::new("hint")
        .child("查看详情")
        .tooltip(|w, cx| {
            Tooltip::element(|_, _| div().child("只读预览，修改不会保存。")).build(w, cx)
        })
}
pub(in super::super) fn hover_card(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    HoverCard::new("member")
        .open_delay(std::time::Duration::from_millis(250))
        .configured(props)
        .trigger(Button::new("profile").label("林晓"))
        .content(|_, _, _| div().p_3().child("产品设计师"))
}
pub(in super::super) fn side_sheet(
    _w: &mut Window,
    _cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let configure = props.configurator::<Sheet>();
    Button::new("sheet")
        .label("打开抽屉")
        .on_click(move |_, w, cx| {
            let configure = configure.clone();
            w.open_sheet_at(Placement::Right, cx, move |sheet: Sheet, _, _| {
                configure(sheet.title("详情").size(px(300.)))
                    .child("草稿")
                    .footer(
                        Button::new("done")
                            .label("完成")
                            .on_click(|_, w, cx| w.close_sheet(cx)),
                    )
            });
        })
}
pub(in super::super) fn menu(
    _w: &mut Window,
    _cx: &mut Context<View>,
    _props: &Props,
) -> impl IntoElement {
    Button::new("view")
        .label("选择视图")
        .on_click(|event, w, cx| {
            Menu::new(vec![
                MenuItem::new("grid", "网格"),
                MenuItem::new("list", "列表"),
            ])
            .on_change(|key, w, cx| {
                Toast::new(key.to_string()).show(w, cx);
            })
            .show_at(event.position(), w, cx);
        })
}
pub(in super::super) fn dropdown_button(
    w: &mut Window,
    cx: &mut Context<View>,
    props: &Props,
) -> impl IntoElement {
    let format = w.use_keyed_state("format", cx, |_, _| SharedString::from("PNG"));
    let selected = format.read(cx).clone();
    DropdownButton::new("export")
        .label(format!("导出为 {selected}"))
        .items(["PNG", "SVG"].map(|kind| MenuItem::new(kind, kind)))
        .configured(props)
        .on_click(move |_, w, cx| {
            Toast::new(selected.to_string()).show(w, cx);
        })
        .on_change(move |v, w, cx| {
            format.update(cx, |s, _| *s = v.clone());
            w.refresh();
        })
}
